//! 删除面 patch 边界环追踪。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use rcmg_topo::{BRepTopology, EdgeId, VertexId};

use super::model::{
    ExactDeleteFaceAnalysisError, ExactDeleteFaceBoundaryEdge, ExactDeleteFaceBoundaryLoop,
};

pub(super) fn trace_boundary_loops(
    topology: &BRepTopology,
    boundaries: &[ExactDeleteFaceBoundaryEdge],
) -> Result<Vec<ExactDeleteFaceBoundaryLoop>, ExactDeleteFaceAnalysisError> {
    let by_edge = boundaries
        .iter()
        .map(|item| (item.edge, item))
        .collect::<BTreeMap<_, _>>();
    let mut adjacency = BTreeMap::<VertexId, Vec<EdgeId>>::new();
    for edge_id in by_edge.keys() {
        let edge = topology
            .edges
            .get(edge_id.0)
            .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)?;
        adjacency
            .entry(edge.start_vertex)
            .or_default()
            .push(*edge_id);
        adjacency.entry(edge.end_vertex).or_default().push(*edge_id);
    }
    for (vertex, edges) in &adjacency {
        match edges.len() {
            2 => {}
            0 | 1 => return Err(ExactDeleteFaceAnalysisError::OpenBoundary(*vertex)),
            _ => return Err(ExactDeleteFaceAnalysisError::BranchingBoundary(*vertex)),
        }
    }

    let mut unused = by_edge.keys().copied().collect::<BTreeSet<_>>();
    let mut output = Vec::new();
    while let Some(first_edge) = unused.pop_first() {
        let first = topology
            .edges
            .get(first_edge.0)
            .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)?;
        let start = first.start_vertex;
        let mut current = first.end_vertex;
        let mut edges = alloc::vec![first_edge];
        let mut vertices = alloc::vec![start];
        let mut retained = by_edge[&first_edge]
            .retained_faces
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        while current != start {
            vertices.push(current);
            let next = adjacency[&current]
                .iter()
                .copied()
                .find(|edge| unused.contains(edge))
                .ok_or(ExactDeleteFaceAnalysisError::OpenBoundary(current))?;
            unused.remove(&next);
            edges.push(next);
            retained.extend(by_edge[&next].retained_faces.iter().copied());
            let edge = topology
                .edges
                .get(next.0)
                .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)?;
            current = if edge.start_vertex == current {
                edge.end_vertex
            } else {
                edge.start_vertex
            };
        }
        output.push(ExactDeleteFaceBoundaryLoop {
            edges,
            vertices,
            retained_faces: retained.into_iter().collect(),
        });
    }
    Ok(output)
}
