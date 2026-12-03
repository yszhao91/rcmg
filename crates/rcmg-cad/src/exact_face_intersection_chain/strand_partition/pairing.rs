//! 高阶交点处的确定性边配对。

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use crate::{
    ExactIntersectionEdge, ExactIntersectionGraph, FaceIntersectionChainError, IntersectionEdgeId,
    IntersectionFaceRef, IntersectionNodeId, IntersectionStrandId,
};

/// 先使用稳定拓扑语义，再以局部切向处理真正的几何交叉。
pub(super) fn pair_high_degree_incident_edges(
    graph: &ExactIntersectionGraph,
    local_face: IntersectionFaceRef,
    node: IntersectionNodeId,
    incident: &[IntersectionEdgeId],
) -> Result<Vec<(IntersectionEdgeId, IntersectionEdgeId)>, FaceIntersectionChainError> {
    let mut pairs = Vec::new();
    let mut consumed = Vec::new();
    let mut strand_groups = Vec::<(IntersectionStrandId, Vec<IntersectionEdgeId>)>::new();
    for edge_id in incident {
        let edge = edge(graph, *edge_id)?;
        if let Some(group) = strand_groups
            .iter_mut()
            .find(|group| group.0 == edge.strand_id)
        {
            group.1.push(*edge_id);
        } else {
            strand_groups.push((edge.strand_id, alloc::vec![*edge_id]));
        }
    }
    for (_, group) in strand_groups {
        if let [first, second] = group.as_slice() {
            consume_pair(*first, *second, &mut consumed, &mut pairs);
        }
    }

    let remaining = remaining_edges(incident, &consumed);
    let mut counterpart_groups = Vec::<(IntersectionFaceRef, Vec<IntersectionEdgeId>)>::new();
    for edge_id in &remaining {
        let counterpart = counterpart_face(edge(graph, *edge_id)?, local_face)?;
        if let Some(group) = counterpart_groups
            .iter_mut()
            .find(|group| group.0 == counterpart)
        {
            group.1.push(*edge_id);
        } else {
            counterpart_groups.push((counterpart, alloc::vec![*edge_id]));
        }
    }
    for (_, group) in counterpart_groups {
        if let [first, second] = group.as_slice() {
            consume_pair(*first, *second, &mut consumed, &mut pairs);
        }
    }

    let mut remaining = remaining_edges(incident, &consumed);
    // 高阶几何节点可以同时承载贯穿 strand 与另一条开放链的端点。
    // 单个未配对边必须保持为独立分量；更多奇数边仍表示拓扑含义不唯一。
    if remaining.len() == 1 {
        return Ok(pairs);
    }
    if !remaining.len().is_multiple_of(2) {
        return Err(invalid_edge_set("odd_remaining_edges", node, &remaining));
    }
    while !remaining.is_empty() {
        if remaining.len() == 2 {
            pairs.push((remaining[0], remaining[1]));
            break;
        }
        let first = remaining[0];
        let first_tangent = outward_tangent(edge(graph, first)?, node)?;
        let mut candidates = remaining[1..]
            .iter()
            .map(|candidate| {
                outward_tangent(edge(graph, *candidate)?, node)
                    .map(|tangent| (*candidate, first_tangent.dot(tangent)))
            })
            .collect::<Result<Vec<_>, _>>()?;
        candidates.sort_by(|first, second| {
            first
                .1
                .total_cmp(&second.1)
                .then_with(|| first.0.0.cmp(&second.0.0))
        });
        let Some(best) = candidates.first().copied() else {
            return Err(invalid_edge_set(
                "missing_tangent_candidate",
                node,
                &remaining,
            ));
        };
        let unique = candidates
            .get(1)
            .is_none_or(|second| second.1 - best.1 > 1.0e-4);
        if best.1 > -0.5 || !unique {
            // 仅诊断已拒绝的节点，保留原边的全部来源与局部面身份。
            #[cfg(feature = "std")]
            if crate::exact_boolean_trace::enabled() {
                for id in &remaining {
                    std::eprintln!(
                        "RCMG ambiguous strand witness: local={local_face:?}, node={:?}, edge={:?}",
                        graph.nodes.get(node.0),
                        graph.edges.get(id.0),
                    );
                }
            }
            return Err(invalid_edge_set(
                if !unique {
                    "ambiguous_tangent_candidate"
                } else {
                    "non_opposed_tangent_candidate"
                },
                node,
                &remaining,
            ));
        }
        pairs.push((first, best.0));
        remaining.retain(|edge_id| *edge_id != first && *edge_id != best.0);
    }
    Ok(pairs)
}

fn invalid_edge_set(
    reason: &str,
    node: IntersectionNodeId,
    edges: &[IntersectionEdgeId],
) -> FaceIntersectionChainError {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        std::eprintln!(
            "RCMG face strand pairing failure: reason={reason}, node={node:?}, edges={edges:?}"
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (reason, node, edges);
    FaceIntersectionChainError::InvalidEdgeSet
}

fn edge(
    graph: &ExactIntersectionGraph,
    edge_id: IntersectionEdgeId,
) -> Result<&ExactIntersectionEdge, FaceIntersectionChainError> {
    graph
        .edges
        .get(edge_id.0)
        .ok_or(FaceIntersectionChainError::InvalidEdgeSet)
}

fn counterpart_face(
    edge: &ExactIntersectionEdge,
    local_face: IntersectionFaceRef,
) -> Result<IntersectionFaceRef, FaceIntersectionChainError> {
    match (
        edge.first_face == local_face,
        edge.second_face == local_face,
    ) {
        (true, false) => Ok(edge.second_face),
        (false, true) => Ok(edge.first_face),
        _ => Err(FaceIntersectionChainError::AmbiguousOperand),
    }
}

fn remaining_edges(
    incident: &[IntersectionEdgeId],
    consumed: &[IntersectionEdgeId],
) -> Vec<IntersectionEdgeId> {
    incident
        .iter()
        .copied()
        .filter(|edge_id| !consumed.contains(edge_id))
        .collect()
}

fn consume_pair(
    first: IntersectionEdgeId,
    second: IntersectionEdgeId,
    consumed: &mut Vec<IntersectionEdgeId>,
    pairs: &mut Vec<(IntersectionEdgeId, IntersectionEdgeId)>,
) {
    if !consumed.contains(&first) && !consumed.contains(&second) {
        consumed.extend([first, second]);
        pairs.push((first, second));
    }
}

fn outward_tangent(
    edge: &ExactIntersectionEdge,
    node: IntersectionNodeId,
) -> Result<XYZ<f32>, FaceIntersectionChainError> {
    let at_start = edge.start == node;
    if !at_start && edge.end != node {
        return Err(FaceIntersectionChainError::InvalidEdgeSet);
    }
    let (start, end) = edge.parameter_range;
    let node_parameter = if at_start { start } else { end };
    let interior_parameter = if at_start {
        start + (end - start) * 1.0e-3
    } else {
        end - (end - start) * 1.0e-3
    };
    let tangent = edge.curve.evaluate(interior_parameter) - edge.curve.evaluate(node_parameter);
    let length = tangent.length();
    if !length.is_finite() || length <= f32::EPSILON {
        return Err(FaceIntersectionChainError::InvalidEdgeSet);
    }
    Ok(tangent / length)
}
