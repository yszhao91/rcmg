//! 已细分 strand 按当前叶子面归属切成连续局部链。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, FaceId};

use crate::{
    ExactIntersectionGraph, FaceFragmentLineage,
    FaceFragmentLineageError, FaceIntersectionChain, IntersectionEdgeId,
    IntersectionMaterializeOptions, build_face_intersection_chain,
};
use crate::exact_intersection_trim::FaceParameterization;

pub(super) fn partition_chain_by_descendant(
    lineage: &FaceFragmentLineage,
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<(FaceIntersectionChain, FaceId)>, FaceFragmentLineageError> {
    let mut runs = Vec::<(FaceId, Vec<IntersectionEdgeId>)>::new();
    for ordered in &chain.ordered_edges {
        let singleton = build_face_intersection_chain(graph, chain.face, &[ordered.edge_id])
            .map_err(FaceFragmentLineageError::ChainPartition)?;
        let face = match lineage.route_chain_parameterized(
            topology,
            graph,
            &singleton,
            surface,
            options,
        ) {
            Err(FaceFragmentLineageError::CrossesDescendants) => {
                return Err(FaceFragmentLineageError::PartitionEdgeCrossesDescendants(
                    ordered.edge_id,
                ));
            }
            Err(FaceFragmentLineageError::OutsideDescendants) => continue,
            result => result?,
        };
        match runs.last_mut() {
            Some((last_face, edges)) if *last_face == face => edges.push(ordered.edge_id),
            _ => runs.push((face, alloc::vec![ordered.edge_id])),
        }
    }
    merge_closed_seam_run(chain, &mut runs);
    runs
        .into_iter()
        .map(|(face, edges)| {
            build_face_intersection_chain(graph, chain.face, &edges)
                .map(|local| (local, face))
                .map_err(FaceFragmentLineageError::ChainPartition)
        })
        .collect()
}

fn merge_closed_seam_run(
    chain: &FaceIntersectionChain,
    runs: &mut Vec<(FaceId, Vec<IntersectionEdgeId>)>,
) {
    if chain.kind != crate::IntersectionComponentKind::ClosedLoop || runs.len() < 2 {
        return;
    }
    let same_face = runs
        .first()
        .zip(runs.last())
        .is_some_and(|(first, last)| first.0 == last.0);
    if !same_face {
        return;
    }
    let (_, mut last_edges) = runs.pop().expect("长度已检查");
    last_edges.append(&mut runs[0].1);
    runs[0].1 = last_edges;
}
