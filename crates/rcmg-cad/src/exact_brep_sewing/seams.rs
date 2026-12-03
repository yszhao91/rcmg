//! 中性缝合来源对应；不以坐标相似定义拓扑身份，不包含Direct作者类型。
use super::{ExactBRepSewingError as Error, ExactBRepSewingInput};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_topo::{CurveGeometry, EdgeId, SurfaceGeometry, VertexId};

/// 一个来源Edge到更早输入的canonical Edge及原生参数方向对应。
pub type BRepSewingEdgeCorrespondence = ((usize, EdgeId), (usize, EdgeId), bool);

/// 跨输入显式共享关系；元组首项为inputs槽，标识均来自该槽原拓扑。
/// 每个输入内的不同原身份保持不同；目标必须是已复制的更早canonical输入。
/// 对应只消费本次调用，不持久化，也不授权容差范围内的其它元素自动合并。
#[derive(Debug, Clone, Default)]
pub struct BRepSewingSeams {
    /// (来源输入/VertexId, canonical输入/VertexId)，每个来源输入内必须为单射。
    pub vertices: Vec<((usize, VertexId), (usize, VertexId))>,
    /// (来源输入/EdgeId, canonical输入/EdgeId, 原生参数首端同向)。
    /// 两端点必须具有与方向一致的显式Vertex对应。
    pub edges: Vec<BRepSewingEdgeCorrespondence>,
}

#[derive(Default)]
pub(super) struct SeamPlan {
    pub(super) vertices: BTreeMap<(usize, VertexId), (usize, VertexId)>,
    pub(super) edges: BTreeMap<(usize, EdgeId), (usize, EdgeId, bool)>,
}

impl SeamPlan {
    pub(super) fn prepare(
        inputs: &[ExactBRepSewingInput<'_>],
        seams: &BRepSewingSeams,
        tolerance: f32,
    ) -> Result<Self, Error> {
        let members = inputs.iter().map(members).collect::<Result<Vec<_>, _>>()?;
        let mut plan = Self::default();
        let mut vertex_targets = BTreeSet::new();
        for &(source, target) in &seams.vertices {
            if source.0 <= target.0
                || !members
                    .get(source.0)
                    .is_some_and(|m| m.0.contains(&source.1))
                || !members
                    .get(target.0)
                    .is_some_and(|m| m.0.contains(&target.1))
                || plan.vertices.insert(source, target).is_some()
                || !vertex_targets.insert((source.0, target))
            {
                return Err(Error::InvalidCorrespondence);
            }
            let a = &inputs[source.0].topology.vertices[source.1.0];
            let b = &inputs[target.0].topology.vertices[target.1.0];
            let limit = crate::exact_numeric_tolerance::accumulated_tolerance_budget(
                a.tolerance.max(b.tolerance),
                tolerance,
                a.point,
                b.point,
            )
            .ok_or(Error::InvalidCorrespondence)?;
            if !matches!(
                classify_point_distance_f32(a.point, b.point, limit),
                Ok(PointDistanceRelation::Within)
            ) {
                return Err(Error::InvalidCorrespondence);
            }
        }
        if plan
            .vertices
            .values()
            .any(|target| plan.vertices.contains_key(target))
        {
            return Err(Error::InvalidCorrespondence);
        }
        let mut edge_targets = BTreeSet::new();
        for &(source, target, same_direction) in &seams.edges {
            if source.0 <= target.0
                || !members
                    .get(source.0)
                    .is_some_and(|m| m.1.contains(&source.1))
                || !members
                    .get(target.0)
                    .is_some_and(|m| m.1.contains(&target.1))
                || plan
                    .edges
                    .insert(source, (target.0, target.1, same_direction))
                    .is_some()
                || !edge_targets.insert((source.0, target))
            {
                return Err(Error::InvalidCorrespondence);
            }
            let a = &inputs[source.0].topology.edges[source.1.0];
            let b = &inputs[target.0].topology.edges[target.1.0];
            let (start, end) = if same_direction {
                (b.start_vertex, b.end_vertex)
            } else {
                (b.end_vertex, b.start_vertex)
            };
            if plan.vertices.get(&(source.0, a.start_vertex)) != Some(&(target.0, start))
                || plan.vertices.get(&(source.0, a.end_vertex)) != Some(&(target.0, end))
            {
                return Err(Error::InvalidCorrespondence);
            }
        }
        if plan
            .edges
            .values()
            .any(|&(input, edge, _)| plan.edges.contains_key(&(input, edge)))
        {
            return Err(Error::InvalidCorrespondence);
        }
        Ok(plan)
    }
}

type Members = (BTreeSet<VertexId>, BTreeSet<EdgeId>);

/// 只验证实际参与面的边界；不能用完整输入中未参与的元素伪造seam。
fn members(input: &ExactBRepSewingInput<'_>) -> Result<Members, Error> {
    let topology = input.topology;
    let mut vertices = BTreeSet::new();
    let mut edges = BTreeSet::new();
    for face in &input.faces {
        let face = topology.faces.get(face.0).ok_or(Error::InvalidReference)?;
        let SurfaceGeometry::Plane(plane) = &face.surface else {
            return Err(Error::InvalidBoundaryGeometry);
        };
        let frame = [plane.origin, plane.u_axis, plane.v_axis];
        if same_oriented_plane_support_f32(frame, frame) != Ok(true) {
            return Err(Error::InvalidBoundaryGeometry);
        }
        for ring in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let ring = topology.loops.get(ring.0).ok_or(Error::InvalidReference)?;
            for usage in &ring.edges {
                if !edges.insert(usage.edge_id) {
                    continue;
                }
                let edge = topology
                    .edges
                    .get(usage.edge_id.0)
                    .ok_or(Error::InvalidReference)?;
                let a = topology
                    .vertices
                    .get(edge.start_vertex.0)
                    .ok_or(Error::InvalidReference)?;
                let b = topology
                    .vertices
                    .get(edge.end_vertex.0)
                    .ok_or(Error::InvalidReference)?;
                let CurveGeometry::Line { start, end } = &edge.curve else {
                    return Err(Error::InvalidBoundaryGeometry);
                };
                if edge.degenerate
                    || !matches!(
                        classify_point_distance_f32(*start, *end, 0.0),
                        Ok(PointDistanceRelation::Outside)
                    )
                    || !a.tolerance.is_finite()
                    || a.tolerance < 0.0
                    || !b.tolerance.is_finite()
                    || b.tolerance < 0.0
                    || !edge.parameter_range.0.is_finite()
                    || !edge.parameter_range.1.is_finite()
                    || edge.parameter_range.0 == edge.parameter_range.1
                    || edge.start_vertex == edge.end_vertex
                    || !matches!(
                        classify_point_distance_f32(a.point, b.point, 0.0),
                        Ok(PointDistanceRelation::Outside)
                    )
                {
                    return Err(Error::InvalidBoundaryGeometry);
                }
                vertices.extend([edge.start_vertex, edge.end_vertex]);
            }
        }
    }
    Ok((vertices, edges))
}
