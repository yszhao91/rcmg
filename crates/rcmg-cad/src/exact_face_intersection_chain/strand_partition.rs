//! 高阶交点处按显式 strand 谱系拆分面局部交线链。

extern crate alloc;

mod pairing;

use alloc::vec::Vec;

use crate::{
    ExactIntersectionGraph, FaceIntersectionChainError, IntersectionEdgeId, IntersectionFaceRef,
    IntersectionNodeId,
};

pub(super) fn partition_face_strands(
    graph: &ExactIntersectionGraph,
    face: IntersectionFaceRef,
    edges: &[IntersectionEdgeId],
) -> Result<Vec<Vec<IntersectionEdgeId>>, FaceIntersectionChainError> {
    let mut adjacency = edges
        .iter()
        .copied()
        .map(|edge| (edge, Vec::<IntersectionEdgeId>::new()))
        .collect::<Vec<_>>();
    let mut nodes = Vec::<IntersectionNodeId>::new();
    for edge_id in edges {
        let edge = graph
            .edges
            .get(edge_id.0)
            .ok_or(FaceIntersectionChainError::InvalidEdgeSet)?;
        for node in [edge.start, edge.end] {
            if !nodes.contains(&node) {
                nodes.push(node);
            }
        }
    }
    nodes.sort_by_key(|node| node.0);

    for node in nodes {
        let incident = edges
            .iter()
            .copied()
            .filter(|edge_id| {
                let edge = &graph.edges[edge_id.0];
                edge.start == node || edge.end == node
            })
            .collect::<Vec<_>>();
        match incident.as_slice() {
            [] | [_] => {}
            [first, second] => {
                let first_edge = &graph.edges[first.0];
                let second_edge = &graph.edges[second.0];
                let first_other = if first_edge.start == node {
                    first_edge.end
                } else {
                    first_edge.start
                };
                let second_other = if second_edge.start == node {
                    second_edge.end
                } else {
                    second_edge.start
                };
                // 两条边连接同一节点对时是重合分支，必须保持各自 strand；
                // 否则端点处会先粘合、内部高阶节点再分流，制造伪 Junction。
                if first_other != second_other || first_edge.strand_id == second_edge.strand_id {
                    connect(&mut adjacency, *first, *second);
                }
            }
            _ => {
                for (first, second) in
                    pairing::pair_high_degree_incident_edges(graph, face, node, &incident)?
                {
                    connect(&mut adjacency, first, second);
                }
            }
        }
    }

    let mut remaining = edges.to_vec();
    remaining.sort_by_key(|edge| edge.0);
    let mut result = Vec::new();
    while let Some(seed) = remaining.first().copied() {
        let mut pending = alloc::vec![seed];
        let mut component = Vec::new();
        while let Some(edge) = pending.pop() {
            if component.contains(&edge) {
                continue;
            }
            component.push(edge);
            let neighbours = adjacency
                .iter()
                .find(|item| item.0 == edge)
                .ok_or(FaceIntersectionChainError::InvalidEdgeSet)?;
            for neighbour in neighbours.1.iter().rev() {
                pending.push(*neighbour);
            }
        }
        component.sort_by_key(|edge| edge.0);
        remaining.retain(|edge| !component.contains(edge));
        result.push(component);
    }
    Ok(result)
}

fn connect(
    adjacency: &mut [(IntersectionEdgeId, Vec<IntersectionEdgeId>)],
    first: IntersectionEdgeId,
    second: IntersectionEdgeId,
) {
    for (edge, neighbours) in adjacency {
        if *edge == first && !neighbours.contains(&second) {
            neighbours.push(second);
        } else if *edge == second && !neighbours.contains(&first) {
            neighbours.push(first);
        }
    }
}
