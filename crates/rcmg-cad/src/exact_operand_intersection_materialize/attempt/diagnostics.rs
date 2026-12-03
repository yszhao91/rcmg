//! 单次物化尝试的结构化调试诊断。

use super::*;

pub(super) fn boundary_overlap_arrangement_error(
    operand: IntersectionOperand,
    error: FaceFragmentLineageError,
    chain_count: usize,
    graph_edges: usize,
) -> OperandIntersectionMaterializeError {
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
        std::eprintln!(
            "RCMG boundary overlap arrangement failure: operand={operand:?}, error={error:?}, chain_count={chain_count}, graph_edges={graph_edges}"
        );
    }
    OperandIntersectionMaterializeError::Routing(error)
}

pub(super) fn trace_unsupported_chain(
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
) {
    if !crate::exact_boolean_trace::timing_enabled() {
        return;
    }
    let edges = chain
        .edges
        .iter()
        .map(|edge_id| {
            let edge = &graph.edges[edge_id.0];
            (
                edge.id,
                edge.start,
                edge.end,
                edge.strand_id,
                edge.parent_edge,
                edge.first_face,
                edge.second_face,
                edge.parameter_range,
                edge.source_name.as_str(),
            )
        })
        .collect::<Vec<_>>();
    std::eprintln!(
        "RCMG unsupported face chain: face={:?}, kind={:?}, nodes={:?}, edges={edges:?}",
        chain.face,
        chain.kind,
        chain.nodes,
    );
}

pub(super) fn boundary_reuse_error(
    error: FaceFragmentLineageError,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    source_geometry: &rcmg_topo::SurfaceGeometry,
) -> OperandIntersectionMaterializeError {
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
        let edges = chain
            .ordered_edges
            .iter()
            .map(|ordered| {
                let edge = &graph.edges[ordered.edge_id.0];
                (
                    edge.id,
                    edge.parameter_range,
                    edge.curve.clone(),
                    edge.source_name.as_str(),
                )
            })
            .collect::<Vec<_>>();
        std::eprintln!(
            "RCMG boundary reuse resolution failure: error={error:?}, source_face={:?}, source_surface={source_geometry:?}, edges={edges:?}",
            chain.face,
        );
    }
    OperandIntersectionMaterializeError::Routing(error)
}

pub(super) fn trace_boundary_refinement_ranges(
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        let ranges = chain
            .ordered_edges
            .iter()
            .filter_map(|ordered| {
                graph.edges.get(ordered.edge_id.0).map(|edge| {
                    (
                        edge.id,
                        edge.parent_edge,
                        edge.strand_id,
                        edge.parameter_range,
                        ordered.forward,
                    )
                })
            })
            .collect::<Vec<_>>();
        eprintln!("RCMG boundary refinement chain ranges: {ranges:?}");
    }
    #[cfg(not(feature = "std"))]
    let _ = (graph, chain);
}
