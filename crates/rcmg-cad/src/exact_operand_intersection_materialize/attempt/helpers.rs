//! 交图细化收集、链替换与谱系维护辅助。

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn collect_following_boundary_refinements(
    candidate: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    pending: &[FaceIntersectionChain],
    current_index: usize,
    lineages: &[FaceFragmentLineage],
    materialized_edges: &[MaterializedIntersectionEdge],
    options: IntersectionMaterializeOptions,
    initial: ExactIntersectionGraph,
) -> Result<ExactIntersectionGraph, OperandIntersectionMaterializeError> {
    let mut refinements = vec![initial];
    let mut boundary_reuse_context = BoundaryReuseContext::new();
    for chain in pending.iter().skip(current_index + 1) {
        let Some(lineage) = lineages
            .iter()
            .find(|lineage| lineage.source_face == chain.face)
        else {
            continue;
        };
        let Some(source_face) = candidate.faces.get(chain.face.face_id.0) else {
            continue;
        };
        let source_geometry = source_face.surface.clone();
        let Some(parameterization) = FaceParameterization::from_geometry(&source_geometry) else {
            continue;
        };
        let mut materialized_snapshot = materialized_edges.to_vec();
        let Ok(BoundaryReuseResolution::RefinedGraph(refined)) =
            crate::exact_face_fragment_lineage::boundary_reuse::resolve_boundary_reuse_cached(
                lineage,
                candidate,
                graph,
                chain,
                parameterization,
                &mut materialized_snapshot,
                options,
                &mut boundary_reuse_context,
            )
        else {
            continue;
        };
        refinements.push(refined);
    }
    crate::exact_face_fragment_lineage::merge_graph_refinements(graph, &refinements)
        .map_err(OperandIntersectionMaterializeError::Routing)
}

pub(super) fn record_outside_exclusions(
    source: &FaceIntersectionChain,
    retained: &[(FaceIntersectionChain, FaceId)],
    excluded: &mut Vec<ExcludedOperandIntersectionEdge>,
) -> bool {
    let mut added = false;
    for ordered in &source.ordered_edges {
        let retained_edge = retained.iter().any(|(chain, _)| {
            chain
                .ordered_edges
                .iter()
                .any(|candidate| candidate.edge_id == ordered.edge_id)
        });
        if retained_edge
            || excluded
                .iter()
                .any(|candidate| candidate.graph_edge == ordered.edge_id)
        {
            continue;
        }
        excluded.push(ExcludedOperandIntersectionEdge {
            graph_edge: ordered.edge_id,
            source_face: source.face,
            reason: OperandIntersectionExclusionReason::OutsideLeafDomains,
        });
        if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
            std::eprintln!(
                "RCMG operand intersection exclusion: operand={:?}, source_face={:?}, graph_edge={:?}",
                source.face.operand,
                source.face,
                ordered.edge_id,
            );
        }
        added = true;
    }
    added
}

pub(super) fn trace_refinement_request(
    reason: &str,
    chain_index: usize,
    face: IntersectionFaceRef,
    before: usize,
    after: usize,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG refinement request: reason={reason}, chain={chain_index}, face={face:?}, graph_edges={before}->{after}"
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (reason, chain_index, face, before, after);
}

pub(super) fn replace_with_singletons(
    pending: &mut Vec<crate::FaceIntersectionChain>,
    chain_index: usize,
    graph: &ExactIntersectionGraph,
    chain: &crate::FaceIntersectionChain,
) -> Result<(), OperandIntersectionMaterializeError> {
    if chain.ordered_edges.len() <= 1 {
        return Err(OperandIntersectionMaterializeError::Routing(
            FaceFragmentLineageError::AmbiguousBoundaryReuse(chain.ordered_edges[0].edge_id),
        ));
    }
    let singles = chain
        .ordered_edges
        .iter()
        .map(|ordered| {
            crate::build_face_intersection_chain(graph, chain.face, &[ordered.edge_id])
                .map_err(OperandIntersectionMaterializeError::ChainExtraction)
        })
        .collect::<Result<Vec<_>, _>>()?;
    pending.remove(chain_index);
    for single in singles.into_iter().rev() {
        pending.insert(chain_index, single);
    }
    Ok(())
}

pub(super) fn source_lineages(chains: &[crate::FaceIntersectionChain]) -> Vec<FaceFragmentLineage> {
    let mut result = Vec::new();
    for chain in chains {
        if result
            .iter()
            .all(|lineage: &FaceFragmentLineage| lineage.source_face != chain.face)
        {
            result.push(FaceFragmentLineage::new(chain.face));
        }
    }
    result.sort_by_key(|lineage| {
        let (kind, index) = match lineage.source_face.operand {
            IntersectionOperand::Target => (0_u8, 0_usize),
            IntersectionOperand::Tool(index) => (1, index),
        };
        (kind, index, lineage.source_face.face_id.0)
    });
    result
}

pub(super) fn replacement_faces(
    target_face: FaceId,
    previous_count: usize,
    current_count: usize,
) -> Result<Vec<FaceId>, OperandIntersectionMaterializeError> {
    if current_count <= previous_count {
        return Err(OperandIntersectionMaterializeError::InvalidSplitResult);
    }
    let mut result = alloc::vec![target_face];
    result.extend((previous_count..current_count).map(FaceId));
    Ok(result)
}
