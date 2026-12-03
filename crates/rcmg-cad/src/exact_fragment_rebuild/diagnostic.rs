//! 布尔片段闭壳失败的来源级结构化诊断。

use alloc::{format, string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, FaceOrientation};

use crate::{
    BooleanFragmentDecision, ClassifiedBooleanFragment,
    exact_brep_sewing::BRepOpenBoundaryEdge,
};

/// 不可定向闭环中的一条邻接约束及其布尔来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonOrientableFragmentStep {
    /// 缝合结果共享边。
    pub edge: usize,
    /// 第一张临时片段面。
    pub first_temporary_face: FaceId,
    /// 第一张面在合并操作数拓扑中的来源。
    pub first_source_face: FaceId,
    /// 第一张面的布尔分类决策。
    pub first_decision: BooleanFragmentDecision,
    /// 第一张面的曲面类型快照。
    pub first_surface: String,
    /// 第一张面应用布尔决策后的拓扑方向。
    pub first_orientation: FaceOrientation,
    /// 第二张临时片段面。
    pub second_temporary_face: FaceId,
    /// 第二张面在合并操作数拓扑中的来源。
    pub second_source_face: FaceId,
    /// 第二张面的布尔分类决策。
    pub second_decision: BooleanFragmentDecision,
    /// 第二张面的曲面类型快照。
    pub second_surface: String,
    /// 第二张面应用布尔决策后的拓扑方向。
    pub second_orientation: FaceOrientation,
    /// 两次有效边使用相同，因而要求相邻面翻转状态不同。
    pub requires_flip: bool,
    /// 第一张面的有效边方向。
    pub first_forward: bool,
    /// 第二张面的有效边方向。
    pub second_forward: bool,
    /// 冲突边起点快照。
    pub edge_anchor: String,
}

/// 将开放边反投影到布尔来源面及其分类决策；只在显式布尔跟踪下输出。
pub(super) fn trace_open_boundary_selections(
    source_topology: &BRepTopology,
    face_map: &[(FaceId, FaceId)],
    selections: &[ClassifiedBooleanFragment],
    boundaries: &[BRepOpenBoundaryEdge],
    tolerance: f32,
) {
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_none() {
        return;
    }
    for boundary in boundaries {
        let temporary_face = FaceId(boundary.face);
        let selected_source = face_map.iter().find_map(|(source, temporary)| {
            (*temporary == temporary_face).then_some(*source)
        });
        let selected_decision = selected_source.and_then(|source| {
            selections
                .iter()
                .find_map(|selection| (selection.face_id == source).then_some(selection.decision))
        });
        let start = boundary.start_bits.map(f32::from_bits);
        let end = boundary.end_bits.map(f32::from_bits);
        let start_point = XYZ::new(start[0], start[1], start[2]);
        let end_point = XYZ::new(end[0], end[1], end[2]);
        let matching_edges = source_topology
            .edges
            .iter()
            .filter(|edge| {
                let edge_start = source_topology.vertices[edge.start_vertex.0].point;
                let edge_end = source_topology.vertices[edge.end_vertex.0].point;
                ((edge_start - start_point).length() <= tolerance
                    && (edge_end - end_point).length() <= tolerance)
                    || ((edge_start - end_point).length() <= tolerance
                        && (edge_end - start_point).length() <= tolerance)
            })
            .map(|edge| edge.id)
            .collect::<Vec<_>>();
        let candidate_uses = matching_edges
            .iter()
            .flat_map(|edge| source_edge_uses(source_topology, selections, *edge))
            .collect::<Vec<_>>();
        let selected_surface = selected_source
            .and_then(|face| source_topology.faces.get(face.0))
            .map(|face| format!("{:?}", face.surface));
        std::eprintln!(
            "RCMG fragment open boundary: sewn_edge={}, temporary_face={:?}, source_face={:?}, decision={:?}, surface={:?}, endpoints=({:?}, {:?}), candidate_edges={:?}, candidate_uses={:?}",
            boundary.edge,
            temporary_face,
            selected_source,
            selected_decision,
            selected_surface,
            start,
            end,
            matching_edges,
            candidate_uses,
        );
    }
}

fn source_edge_uses(
    topology: &BRepTopology,
    selections: &[ClassifiedBooleanFragment],
    edge: EdgeId,
) -> Vec<String> {
    topology
        .faces
        .iter()
        .filter(|face| {
            core::iter::once(face.outer_loop)
                .chain(face.inner_loops.iter().copied())
                .any(|loop_id| {
                    topology.loops[loop_id.0]
                        .edges
                        .iter()
                        .any(|usage| usage.edge_id == edge)
                })
        })
        .map(|face| {
            let decision = selections
                .iter()
                .find_map(|selection| {
                    (selection.face_id == face.id).then_some(selection.decision)
                });
            format!(
                "face={:?}, decision={:?}, surface={:?}",
                face.id, decision, face.surface
            )
        })
        .collect()
}
