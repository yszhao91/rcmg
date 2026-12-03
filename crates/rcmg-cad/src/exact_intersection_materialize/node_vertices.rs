//! 原闭链图点/曲线点恢复与局部容差正文；复用策略由旧selector或GraphNode映射明确提供。
use crate::{
    IntersectionEdgeId, IntersectionMaterializeError,
    exact_numeric_tolerance::accumulated_tolerance_budget,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, VertexId};
pub(super) fn validate_tolerances(
    graph: f32,
    operation: f32,
) -> Result<(), IntersectionMaterializeError> {
    if !graph.is_finite() || graph < 0. || !operation.is_finite() || operation < 0. {
        return Err(IntersectionMaterializeError::InvalidOptions);
    }
    Ok(())
}
pub(crate) fn existing(
    topology: &mut BRepTopology,
    vertex_id: VertexId,
    curve_point: XYZ<f32>,
    graph_edge: IntersectionEdgeId,
    start: bool,
    operation_tolerance: f32,
) -> Result<VertexId, IntersectionMaterializeError> {
    let vertex = topology
        .vertices
        .get(vertex_id.0)
        .ok_or(IntersectionMaterializeError::InvalidComponent)?;
    let vertex_tolerance = vertex.tolerance;
    let residual = (vertex.point - curve_point).length();
    let budget = accumulated_tolerance_budget(
        vertex_tolerance,
        operation_tolerance,
        vertex.point,
        curve_point,
    )
    .ok_or(IntersectionMaterializeError::InvalidOptions)?;
    if !residual.is_finite() || residual > budget {
        return Err(
            IntersectionMaterializeError::ClosedEndpointResidualExceeded {
                graph_edge,
                start,
                residual_bits: residual.to_bits(),
                budget_bits: budget.to_bits(),
            },
        );
    }
    topology.vertices[vertex_id.0].tolerance = vertex_tolerance.max(residual);
    Ok(vertex_id)
}
pub(crate) fn fresh(
    topology: &mut BRepTopology,
    node_point: XYZ<f32>,
    curve_point: XYZ<f32>,
    graph_edge: IntersectionEdgeId,
    start: bool,
    graph_tolerance: f32,
    operation_tolerance: f32,
) -> Result<VertexId, IntersectionMaterializeError> {
    validate_tolerances(graph_tolerance, operation_tolerance)?;
    let residual = (node_point - curve_point).length();
    let budget = accumulated_tolerance_budget(
        graph_tolerance,
        operation_tolerance,
        node_point,
        curve_point,
    )
    .ok_or(IntersectionMaterializeError::InvalidOptions)?;
    if !residual.is_finite() || residual > budget {
        return Err(
            IntersectionMaterializeError::ClosedEndpointResidualExceeded {
                graph_edge,
                start,
                residual_bits: residual.to_bits(),
                budget_bits: budget.to_bits(),
            },
        );
    }
    let id = topology.add_vertex(node_point);
    topology.vertices[id.0].tolerance = operation_tolerance.max(residual);
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn different_graph_nodes_are_not_welded_by_near_or_identical_world_coordinates() {
        let mut t = BRepTopology::new();
        let p = XYZ::new(1., 0., 1.25);
        let a = fresh(&mut t, p, p, IntersectionEdgeId(0), true, 1e-5, 1e-5).unwrap();
        let b = fresh(&mut t, p, p, IntersectionEdgeId(1), true, 1e-5, 1e-5).unwrap();
        assert_ne!(a, b);
        assert_eq!(t.vertices.len(), 2);
        assert_eq!(
            existing(&mut t, a, p, IntersectionEdgeId(1), false, 1e-5).unwrap(),
            a
        );
        let count = t.vertices.len();
        assert!(
            fresh(
                &mut t,
                p,
                XYZ::new(2., 0., 1.25),
                IntersectionEdgeId(2),
                true,
                1e-5,
                1e-5
            )
            .is_err()
        );
        assert_eq!(t.vertices.len(), count);
    }
}
