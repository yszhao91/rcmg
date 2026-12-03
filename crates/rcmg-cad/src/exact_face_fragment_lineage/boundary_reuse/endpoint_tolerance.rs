//! 既有边界复用时的拓扑端点容差认证与局部传播。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeId, VertexId};

use super::partial_edge_split_plan::parameter_endpoint;
mod canonical_mapping;
use super::{CertifiedBoundaryReuse, ExactIntersectionGraph, FaceFragmentLineageError};
use crate::exact_numeric_tolerance::accumulated_tolerance_budget;

#[derive(Debug, Clone, Copy)]
struct EndpointDemand {
    vertex: VertexId,
    graph_point: XYZ<f32>,
    graph_edge: crate::IntersectionEdgeId,
    brep_edge: EdgeId,
    graph_parameter: f32,
    reversed: bool,
}

/// 先计划同一Line所有者的端点映射，再沿原残差证书更新顶点，最后不可失败发布映射。
/// 原只读records传播入口保留；生产commit只走本入口，身份审计无需扩大参数ULP。
pub(super) fn commit_reused_endpoint_tolerances(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    records: &mut [CertifiedBoundaryReuse],
    operation_tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    let planned = canonical_mapping::plan(topology, graph, records, operation_tolerance)?;
    propagate_reused_endpoint_tolerances(topology, graph, records, operation_tolerance)?;
    for (index, mapping) in planned {
        records[index] = mapping;
    }
    Ok(())
}

/// 在不放宽操作全局容差的前提下，传播已认证复用边的局部顶点容差。
///
/// 单个端点只能消费“顶点既有容差 + 本次操作容差”的预算。所有端点先完成认证，
/// 再统一更新拓扑，因此失败不会留下部分容差修改。
pub(super) fn propagate_reused_endpoint_tolerances(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    records: &[CertifiedBoundaryReuse],
    operation_tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    if !operation_tolerance.is_finite() || operation_tolerance < 0.0 {
        return Err(FaceFragmentLineageError::InvalidInput);
    }
    let mut demands = Vec::with_capacity(records.len() * 2);
    for record in records {
        let graph_edge = graph
            .edges
            .get(record.graph_edge.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let brep_edge = topology
            .get_edge(record.brep_edge)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        for graph_parameter in [record.graph_subrange.0, record.graph_subrange.1] {
            let brep_parameter = record
                .brep_parameter_from_graph(graph_parameter)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            let vertex = parameter_endpoint(brep_edge, brep_parameter, operation_tolerance)?
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            demands.push(EndpointDemand {
                vertex,
                graph_point: graph_edge.curve.evaluate(graph_parameter),
                graph_edge: record.graph_edge,
                brep_edge: record.brep_edge,
                graph_parameter,
                reversed: record.reversed,
            });
        }
    }
    certify_and_apply(topology, &demands, operation_tolerance)
}

fn certify_and_apply(
    topology: &mut BRepTopology,
    demands: &[EndpointDemand],
    operation_tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    let mut updates = Vec::<(VertexId, f32)>::new();
    for demand in demands {
        let vertex = topology
            .get_vertex(demand.vertex)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if !vertex.tolerance.is_finite() || vertex.tolerance < 0.0 {
            return Err(FaceFragmentLineageError::InvalidInput);
        }
        let residual = (vertex.point - demand.graph_point).length();
        let budget = accumulated_tolerance_budget(
            vertex.tolerance,
            operation_tolerance,
            vertex.point,
            demand.graph_point,
        )
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if !residual.is_finite() || residual > budget {
            return Err(FaceFragmentLineageError::BoundaryReuseResidual {
                graph_edge: demand.graph_edge,
                brep_edge: demand.brep_edge,
                vertex: demand.vertex,
                graph_parameter_bits: demand.graph_parameter.to_bits(),
                residual_bits: residual.to_bits(),
                budget_bits: budget.to_bits(),
                reversed: demand.reversed,
            });
        }
        if residual > vertex.tolerance {
            match updates.iter_mut().find(|update| update.0 == demand.vertex) {
                Some(update) => update.1 = update.1.max(residual),
                None => updates.push((demand.vertex, residual)),
            }
        }
    }
    for (vertex_id, tolerance) in updates {
        topology
            .get_vertex_mut(vertex_id)
            .ok_or(FaceFragmentLineageError::InvalidInput)?
            .tolerance = tolerance;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn residual_inside_accumulated_budget_expands_only_local_vertex() {
        let mut topology = BRepTopology::new();
        let vertex = topology.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        certify_and_apply(
            &mut topology,
            &[EndpointDemand {
                vertex,
                graph_point: XYZ::new(1.5e-6, 0.0, 0.0),
                graph_edge: crate::IntersectionEdgeId(0),
                brep_edge: EdgeId(0),
                graph_parameter: 0.0,
                reversed: false,
            }],
            1.0e-6,
        )
        .expect("有效容差预算应可认证");
        assert_eq!(topology.get_vertex(vertex).unwrap().tolerance, 1.5e-6);
    }

    #[test]
    fn residual_outside_accumulated_budget_leaves_topology_unchanged() {
        let mut topology = BRepTopology::new();
        let vertex = topology.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let error = certify_and_apply(
            &mut topology,
            &[EndpointDemand {
                vertex,
                graph_point: XYZ::new(4.0e-6, 0.0, 0.0),
                graph_edge: crate::IntersectionEdgeId(0),
                brep_edge: EdgeId(0),
                graph_parameter: 0.0,
                reversed: false,
            }],
            1.0e-6,
        )
        .expect_err("已认证重合的端点超预算必须报告内核一致性错误");
        assert!(matches!(
            error,
            FaceFragmentLineageError::BoundaryReuseResidual { .. }
        ));
        assert_eq!(topology.get_vertex(vertex).unwrap().tolerance, 1.0e-6);
    }

    #[test]
    fn native_parameter_selects_topological_endpoint_independent_of_mapping_direction() {
        let mut topology = BRepTopology::new();
        let start = topology.add_vertex(XYZ::new(2., 0., 0.));
        let end = topology.add_vertex(XYZ::new(6., 0., 0.));
        let edge = topology.add_edge(
            start,
            end,
            rcmg_topo::CurveGeometry::Line {
                start: XYZ::new(0., 0., 0.),
                end: XYZ::new(1., 0., 0.),
            },
            (2., 6.),
        );
        let value = &mut topology.edges[edge.0];
        assert_eq!(parameter_endpoint(value, 2., 0.), Ok(Some(start)));
        assert_eq!(parameter_endpoint(value, 6., 0.), Ok(Some(end)));
        // 只测原局部参数策略，不把降序range宣称为合法持久作者。
        value.parameter_range = (6., 2.);
        core::mem::swap(&mut value.start_vertex, &mut value.end_vertex);
        assert_eq!(
            parameter_endpoint(value, 6., 0.),
            Ok(Some(value.start_vertex))
        );
    }
}
