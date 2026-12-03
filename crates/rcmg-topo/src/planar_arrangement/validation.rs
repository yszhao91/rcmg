//! 平面排列 DCEL 的完整引用与方向不变量验证。

use alloc::vec::Vec;

use super::types::PlanarArrangement;

/// 平面排列验证问题类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarValidationIssueKind {
    /// 节点引用了越界或不从该节点出发的半边。
    InvalidNodeOutgoing,
    /// 半边端点越界。
    InvalidEdgeEndpoint,
    /// twin 越界、不互反或端点方向不相反。
    InvalidTwin,
    /// next/previous 越界或不互反。
    InvalidCycleLink,
    /// 环引用无效或半边未回指该环。
    InvalidCycle,
    /// 面边界引用无效或方向错误。
    InvalidFaceBoundary,
    /// 半边、环和面的 incident-face 关系不一致。
    InvalidFaceIncidence,
    /// 稀疏共享来源的canonical half索引或代表参数关系无效。
    InvalidSourceSpans,
}

/// 一个定位到结构索引的验证问题。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanarValidationIssue {
    /// 问题类型。
    pub kind: PlanarValidationIssueKind,
    /// 对应节点、半边、环或面的索引。
    pub entity_index: usize,
}

/// 可一次返回全部问题的验证报告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanarValidationReport {
    /// 全部不变量问题。
    pub issues: Vec<PlanarValidationIssue>,
}

impl PlanarValidationReport {
    /// 当前排列是否满足全部 DCEL 不变量。
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// 验证节点、半边、环和面的双向引用及方向约束。
pub fn validate_planar_arrangement<I: Ord>(
    arrangement: &PlanarArrangement<I>,
) -> PlanarValidationReport {
    let mut report = PlanarValidationReport::default();
    // 来源ID本就采用构图/访问器的Ord合同；完整侧表资格只借同一个atom_sources核。
    // 逐实际key另抓孤立/非canonical侧表，不只从有效half向外看而漏掉孤立条目。
    for &key in arrangement.shared_source_spans.keys() {
        if arrangement
            .half_edges
            .get(key)
            .is_none_or(|edge| key != key.min(edge.twin) || arrangement.atom_sources(key).is_none())
        {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidSourceSpans,
                key,
            );
        }
    }
    for (node_index, node) in arrangement.nodes.iter().enumerate() {
        for edge in &node.outgoing {
            if arrangement
                .half_edges
                .get(*edge)
                .is_none_or(|value| value.origin != node_index)
            {
                push(
                    &mut report,
                    PlanarValidationIssueKind::InvalidNodeOutgoing,
                    node_index,
                );
            }
        }
    }
    for (edge_index, edge) in arrangement.half_edges.iter().enumerate() {
        if edge.origin >= arrangement.nodes.len() || edge.target >= arrangement.nodes.len() {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidEdgeEndpoint,
                edge_index,
            );
        }
        if arrangement.half_edges.get(edge.twin).is_none_or(|twin| {
            twin.twin != edge_index || twin.origin != edge.target || twin.target != edge.origin
        }) {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidTwin,
                edge_index,
            );
        }
        if edge.next.is_some_and(|next| {
            arrangement
                .half_edges
                .get(next)
                .is_none_or(|value| value.previous != Some(edge_index))
        }) || edge.previous.is_some_and(|previous| {
            arrangement
                .half_edges
                .get(previous)
                .is_none_or(|value| value.next != Some(edge_index))
        }) {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidCycleLink,
                edge_index,
            );
        }
        if edge.cycle.is_some_and(|cycle| {
            arrangement
                .cycles
                .get(cycle)
                .is_none_or(|value| !value.half_edge_ids.contains(&edge_index))
        }) {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidCycle,
                edge_index,
            );
        }
        if edge.face
            != edge
                .cycle
                .and_then(|cycle| arrangement.cycles.get(cycle))
                .and_then(|cycle| cycle.face)
        {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidFaceIncidence,
                edge_index,
            );
        }
    }
    for (cycle_index, cycle) in arrangement.cycles.iter().enumerate() {
        if cycle.half_edge_ids.len() != cycle.node_ids.len()
            || cycle
                .half_edge_ids
                .iter()
                .enumerate()
                .any(|(position, edge)| {
                    arrangement.half_edges.get(*edge).is_none_or(|value| {
                        value.cycle != Some(cycle_index) || value.origin != cycle.node_ids[position]
                    })
                })
        {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidCycle,
                cycle_index,
            );
        }
    }
    for (face_index, face) in arrangement.faces.iter().enumerate() {
        let outer_valid = arrangement
            .cycles
            .get(face.outer_cycle)
            .is_some_and(|cycle| cycle.signed_area > 0.0 && cycle.face == Some(face_index));
        let inner_valid = face.inner_cycles.iter().all(|cycle| {
            arrangement
                .cycles
                .get(*cycle)
                .is_some_and(|value| value.signed_area < 0.0 && value.face == Some(face_index))
        });
        if !outer_valid || !inner_valid {
            push(
                &mut report,
                PlanarValidationIssueKind::InvalidFaceBoundary,
                face_index,
            );
        }
    }
    report
}

fn push(report: &mut PlanarValidationReport, kind: PlanarValidationIssueKind, entity_index: usize) {
    report
        .issues
        .push(PlanarValidationIssue { kind, entity_index });
}
