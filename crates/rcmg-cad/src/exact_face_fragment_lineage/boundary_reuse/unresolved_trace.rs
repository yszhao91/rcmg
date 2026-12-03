//! 叶子边界路由未收敛时的受限空间候选诊断。

extern crate alloc;

use alloc::vec::Vec;

use super::BoundaryOccurrence;
use crate::{ExactIntersectionGraph, FaceIntersectionChain};

pub(super) fn trace_unresolved_boundary_chain(
    topology: &rcmg_topo::BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    boundaries: &[BoundaryOccurrence],
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        for ordered in &chain.ordered_edges {
            let Some(edge) = graph.edges.get(ordered.edge_id.0) else {
                continue;
            };
            let parent_range = super::parent_parameter_range(graph, edge);
            let Ok((curve, authority_range)) =
                crate::exact_intersection_curve_brep::brep_curve(&edge.curve, parent_range)
            else {
                continue;
            };
            let curve_range = (
                super::remap_parameter(
                    edge.parameter_range.0,
                    parent_range,
                    authority_range,
                ),
                super::remap_parameter(
                    edge.parameter_range.1,
                    parent_range,
                    authority_range,
                ),
            );
            let source_points = [
                rcmg_topo::evaluate_curve(&curve, curve_range.0),
                rcmg_topo::evaluate_curve(&curve, curve_range.1),
            ];
            let mut candidates = boundaries
                .iter()
                .filter_map(|boundary| {
                    let boundary_edge = topology.edges.get(boundary.edge_id.0)?;
                    let boundary_points = [
                        rcmg_topo::evaluate_curve(
                            &boundary_edge.curve,
                            boundary.parameter_range.0,
                        ),
                        rcmg_topo::evaluate_curve(
                            &boundary_edge.curve,
                            boundary.parameter_range.1,
                        ),
                    ];
                    let forward = (source_points[0] - boundary_points[0])
                        .length()
                        .max((source_points[1] - boundary_points[1]).length());
                    let reversed = (source_points[0] - boundary_points[1])
                        .length()
                        .max((source_points[1] - boundary_points[0]).length());
                    Some((
                        forward.min(reversed),
                        boundary.edge_id,
                        crate::exact_brep_diagnostics::curve_kind(&boundary_edge.curve),
                        boundary.parameter_range,
                    ))
                })
                .collect::<Vec<_>>();
            candidates.sort_by(|first, second| first.0.total_cmp(&second.0));
            candidates.truncate(8);
            let mut topology_candidates = topology
                .edges
                .iter()
                .map(|candidate| {
                    let points = [
                        rcmg_topo::evaluate_curve(&candidate.curve, candidate.parameter_range.0),
                        rcmg_topo::evaluate_curve(&candidate.curve, candidate.parameter_range.1),
                    ];
                    let forward = (source_points[0] - points[0])
                        .length()
                        .max((source_points[1] - points[1]).length());
                    let reversed = (source_points[0] - points[1])
                        .length()
                        .max((source_points[1] - points[0]).length());
                    (
                        forward.min(reversed),
                        candidate.id,
                        crate::exact_brep_diagnostics::curve_kind(&candidate.curve),
                        candidate.parameter_range,
                        boundaries
                            .iter()
                            .any(|boundary| boundary.edge_id == candidate.id),
                    )
                })
                .collect::<Vec<_>>();
            topology_candidates.sort_by(|first, second| first.0.total_cmp(&second.0));
            topology_candidates.truncate(8);
            eprintln!(
                "RCMG unresolved boundary chain: graph_edge={:?}, graph_range={:?}, parent_range={parent_range:?}, source={:?}{curve_range:?}, leaf_candidates={candidates:?}, topology_candidates={topology_candidates:?}",
                edge.id,
                edge.parameter_range,
                crate::exact_brep_diagnostics::curve_kind(&curve),
            );
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = (topology, graph, chain, boundaries);
}
