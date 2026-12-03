use alloc::{collections::BTreeSet, vec::Vec};

use super::{
    topology::RadialEdgeTopology,
    types::{
        RadialEdgeClosure, RadialEdgeId, RadialFaceId, RadialLoopId, RadialLoopRole, RadialUseId,
        RadialVertexId,
    },
};

/// 验证问题关联的拓扑实体。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialTopologyEntity {
    /// 顶点。
    Vertex(RadialVertexId),
    /// 几何边。
    Edge(RadialEdgeId),
    /// 面。
    Face(RadialFaceId),
    /// 面内环。
    Loop(RadialLoopId),
    /// 有向 edge-use。
    Use(RadialUseId),
}

/// Radial-edge 不变量问题类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialValidationIssueKind {
    /// 引用目标不存在。
    MissingReference,
    /// 被引用对象不属于预期 owner。
    OwnerMismatch,
    /// 前后链接不是互逆关系。
    BrokenReciprocity,
    /// 循环未闭合或进入了其他循环。
    OpenCycle,
    /// 对象无法从 owner 的入口循环到达。
    UnreachableFromOwner,
    /// 面环中的有向边端点没有首尾连接。
    BoundaryVertexMismatch,
    /// 边的开放/闭合类型与端点关系不一致。
    EdgeClosureMismatch,
    /// 有边界的面没有外环。
    MissingOuterLoop,
    /// 一个面登记了多个外环。
    MultipleOuterLoops,
}

/// 一个可定位的 radial-edge 验证问题。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialValidationIssue {
    /// 问题类型。
    pub kind: RadialValidationIssueKind,
    /// 发生问题的实体。
    pub entity: RadialTopologyEntity,
    /// 可用时提供关联实体。
    pub related: Option<RadialTopologyEntity>,
}

/// 完整 radial-edge 不变量报告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RadialValidationReport {
    /// 全部验证问题。
    pub issues: Vec<RadialValidationIssue>,
}

impl RadialValidationReport {
    /// 没有发现结构问题时返回真。
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

impl RadialEdgeTopology {
    /// 验证引用、owner、互逆链接、循环闭合和入口可达性。
    pub fn validate(&self) -> RadialValidationReport {
        let mut issues = Vec::new();
        self.validate_edges(&mut issues);
        self.validate_faces(&mut issues);
        self.validate_loops(&mut issues);
        self.validate_uses(&mut issues);
        RadialValidationReport { issues }
    }

    fn validate_edges(&self, issues: &mut Vec<RadialValidationIssue>) {
        for edge in self.edges.values() {
            let closure_matches = match edge.closure {
                RadialEdgeClosure::Open => edge.vertices[0] != edge.vertices[1],
                RadialEdgeClosure::Closed => edge.vertices[0] == edge.vertices[1],
            };
            if !closure_matches {
                push(
                    issues,
                    RadialValidationIssueKind::EdgeClosureMismatch,
                    RadialTopologyEntity::Edge(edge.id),
                    None,
                );
            }
            for vertex in edge.vertices {
                if !self.vertices.contains_key(&vertex) {
                    push(
                        issues,
                        RadialValidationIssueKind::MissingReference,
                        RadialTopologyEntity::Edge(edge.id),
                        Some(RadialTopologyEntity::Vertex(vertex)),
                    );
                }
            }
            let expected = self
                .uses
                .values()
                .filter(|item| item.edge == edge.id)
                .map(|item| item.id)
                .collect::<BTreeSet<_>>();
            let reached = edge
                .first_use
                .and_then(|first| self.walk_use_cycle(first, true, issues))
                .unwrap_or_default();
            report_use_coverage(
                RadialTopologyEntity::Edge(edge.id),
                expected,
                reached,
                issues,
            );
        }
    }

    fn validate_faces(&self, issues: &mut Vec<RadialValidationIssue>) {
        for face in self.faces.values() {
            let expected = self
                .loops
                .values()
                .filter(|item| item.face == face.id)
                .map(|item| item.id)
                .collect::<BTreeSet<_>>();
            let outer_count = self
                .loops
                .values()
                .filter(|item| item.face == face.id && item.role == RadialLoopRole::Outer)
                .count();
            if !expected.is_empty() && outer_count == 0 {
                push(
                    issues,
                    RadialValidationIssueKind::MissingOuterLoop,
                    RadialTopologyEntity::Face(face.id),
                    None,
                );
            } else if outer_count > 1 {
                push(
                    issues,
                    RadialValidationIssueKind::MultipleOuterLoops,
                    RadialTopologyEntity::Face(face.id),
                    None,
                );
            }
            let reached = face
                .first_loop
                .and_then(|first| self.walk_loop_cycle(first, issues))
                .unwrap_or_default();
            for loop_id in expected.difference(&reached) {
                push(
                    issues,
                    RadialValidationIssueKind::UnreachableFromOwner,
                    RadialTopologyEntity::Loop(*loop_id),
                    Some(RadialTopologyEntity::Face(face.id)),
                );
            }
            for loop_id in reached.difference(&expected) {
                push(
                    issues,
                    RadialValidationIssueKind::OwnerMismatch,
                    RadialTopologyEntity::Loop(*loop_id),
                    Some(RadialTopologyEntity::Face(face.id)),
                );
            }
        }
    }

    fn validate_loops(&self, issues: &mut Vec<RadialValidationIssue>) {
        for loop_item in self.loops.values() {
            if !self.faces.contains_key(&loop_item.face) {
                push(
                    issues,
                    RadialValidationIssueKind::MissingReference,
                    RadialTopologyEntity::Loop(loop_item.id),
                    Some(RadialTopologyEntity::Face(loop_item.face)),
                );
            }
            self.check_loop_reciprocity(
                loop_item.id,
                loop_item.next_loop,
                loop_item.previous_loop,
                issues,
            );
            let expected = self
                .uses
                .values()
                .filter(|item| item.loop_id == loop_item.id)
                .map(|item| item.id)
                .collect::<BTreeSet<_>>();
            let reached = loop_item
                .first_use
                .and_then(|first| self.walk_use_cycle(first, false, issues))
                .unwrap_or_default();
            report_use_coverage(
                RadialTopologyEntity::Loop(loop_item.id),
                expected,
                reached,
                issues,
            );
            if matches!(self.loop_is_vertex_closed(loop_item.id), Ok(false)) {
                push(
                    issues,
                    RadialValidationIssueKind::BoundaryVertexMismatch,
                    RadialTopologyEntity::Loop(loop_item.id),
                    None,
                );
            }
        }
    }

    fn validate_uses(&self, issues: &mut Vec<RadialValidationIssue>) {
        for edge_use in self.uses.values() {
            let entity = RadialTopologyEntity::Use(edge_use.id);
            if !self.edges.contains_key(&edge_use.edge) {
                push(
                    issues,
                    RadialValidationIssueKind::MissingReference,
                    entity,
                    Some(RadialTopologyEntity::Edge(edge_use.edge)),
                );
            }
            if !self.loops.contains_key(&edge_use.loop_id) {
                push(
                    issues,
                    RadialValidationIssueKind::MissingReference,
                    entity,
                    Some(RadialTopologyEntity::Loop(edge_use.loop_id)),
                );
            }
            self.check_use_pair(edge_use.id, edge_use.next, edge_use.previous, false, issues);
            self.check_use_pair(
                edge_use.id,
                edge_use.radial_next,
                edge_use.radial_previous,
                true,
                issues,
            );
        }
    }

    fn check_loop_reciprocity(
        &self,
        id: RadialLoopId,
        next: RadialLoopId,
        previous: RadialLoopId,
        issues: &mut Vec<RadialValidationIssue>,
    ) {
        let entity = RadialTopologyEntity::Loop(id);
        let Some(next_item) = self.loops.get(&next) else {
            push(
                issues,
                RadialValidationIssueKind::MissingReference,
                entity,
                Some(RadialTopologyEntity::Loop(next)),
            );
            return;
        };
        let Some(previous_item) = self.loops.get(&previous) else {
            push(
                issues,
                RadialValidationIssueKind::MissingReference,
                entity,
                Some(RadialTopologyEntity::Loop(previous)),
            );
            return;
        };
        if next_item.previous_loop != id || previous_item.next_loop != id {
            push(
                issues,
                RadialValidationIssueKind::BrokenReciprocity,
                entity,
                None,
            );
        }
        if next_item.face != previous_item.face || next_item.face != self.loops[&id].face {
            push(
                issues,
                RadialValidationIssueKind::OwnerMismatch,
                entity,
                Some(RadialTopologyEntity::Face(self.loops[&id].face)),
            );
        }
    }

    fn check_use_pair(
        &self,
        id: RadialUseId,
        next: RadialUseId,
        previous: RadialUseId,
        radial: bool,
        issues: &mut Vec<RadialValidationIssue>,
    ) {
        let entity = RadialTopologyEntity::Use(id);
        let (Some(next_item), Some(previous_item)) =
            (self.uses.get(&next), self.uses.get(&previous))
        else {
            push(
                issues,
                RadialValidationIssueKind::MissingReference,
                entity,
                None,
            );
            return;
        };
        let reciprocal = if radial {
            next_item.radial_previous == id && previous_item.radial_next == id
        } else {
            next_item.previous == id && previous_item.next == id
        };
        if !reciprocal {
            push(
                issues,
                RadialValidationIssueKind::BrokenReciprocity,
                entity,
                None,
            );
        }
        let owner_matches = if radial {
            next_item.edge == self.uses[&id].edge && previous_item.edge == self.uses[&id].edge
        } else {
            next_item.loop_id == self.uses[&id].loop_id
                && previous_item.loop_id == self.uses[&id].loop_id
        };
        if !owner_matches {
            push(
                issues,
                RadialValidationIssueKind::OwnerMismatch,
                entity,
                None,
            );
        }
    }

    fn walk_use_cycle(
        &self,
        first: RadialUseId,
        radial: bool,
        issues: &mut Vec<RadialValidationIssue>,
    ) -> Option<BTreeSet<RadialUseId>> {
        let mut reached = BTreeSet::new();
        let mut current = first;
        loop {
            if !reached.insert(current) {
                if current != first {
                    push(
                        issues,
                        RadialValidationIssueKind::OpenCycle,
                        RadialTopologyEntity::Use(first),
                        Some(RadialTopologyEntity::Use(current)),
                    );
                }
                return Some(reached);
            }
            let Some(item) = self.uses.get(&current) else {
                push(
                    issues,
                    RadialValidationIssueKind::MissingReference,
                    RadialTopologyEntity::Use(first),
                    Some(RadialTopologyEntity::Use(current)),
                );
                return None;
            };
            current = if radial { item.radial_next } else { item.next };
        }
    }

    fn walk_loop_cycle(
        &self,
        first: RadialLoopId,
        issues: &mut Vec<RadialValidationIssue>,
    ) -> Option<BTreeSet<RadialLoopId>> {
        let mut reached = BTreeSet::new();
        let mut current = first;
        loop {
            if !reached.insert(current) {
                if current != first {
                    push(
                        issues,
                        RadialValidationIssueKind::OpenCycle,
                        RadialTopologyEntity::Loop(first),
                        Some(RadialTopologyEntity::Loop(current)),
                    );
                }
                return Some(reached);
            }
            let Some(item) = self.loops.get(&current) else {
                push(
                    issues,
                    RadialValidationIssueKind::MissingReference,
                    RadialTopologyEntity::Loop(first),
                    Some(RadialTopologyEntity::Loop(current)),
                );
                return None;
            };
            current = item.next_loop;
        }
    }
}

fn report_use_coverage(
    owner: RadialTopologyEntity,
    expected: BTreeSet<RadialUseId>,
    reached: BTreeSet<RadialUseId>,
    issues: &mut Vec<RadialValidationIssue>,
) {
    for use_id in expected.difference(&reached) {
        push(
            issues,
            RadialValidationIssueKind::UnreachableFromOwner,
            RadialTopologyEntity::Use(*use_id),
            Some(owner),
        );
    }
    for use_id in reached.difference(&expected) {
        push(
            issues,
            RadialValidationIssueKind::OwnerMismatch,
            RadialTopologyEntity::Use(*use_id),
            Some(owner),
        );
    }
}

fn push(
    issues: &mut Vec<RadialValidationIssue>,
    kind: RadialValidationIssueKind,
    entity: RadialTopologyEntity,
    related: Option<RadialTopologyEntity>,
) {
    issues.push(RadialValidationIssue {
        kind,
        entity,
        related,
    });
}
