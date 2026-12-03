//! 全局交线图在单个操作数面上的局部连通链视图。

extern crate alloc;

mod strand_partition;

use alloc::vec::Vec;
use core::fmt;

use crate::{
    ExactIntersectionGraph, IntersectionComponentKind, IntersectionEdgeId, IntersectionFaceRef,
    IntersectionGraphError, IntersectionNodeId, IntersectionOperand,
};

/// 一条确定方向的局部交线边。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrientedIntersectionEdge {
    /// 全局交线图边。
    pub edge_id: IntersectionEdgeId,
    /// 是否沿全局交边的起点到终点方向遍历。
    pub forward: bool,
}

/// 一张操作数面上的一个局部交线连通分量。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceIntersectionChain {
    /// 所属操作数面。
    pub face: IntersectionFaceRef,
    /// 局部拓扑类型。
    pub kind: IntersectionComponentKind,
    /// 局部节点集合。
    pub nodes: Vec<IntersectionNodeId>,
    /// 原始交线边集合。
    pub edges: Vec<IntersectionEdgeId>,
    /// 开放链或闭环的确定性有向顺序；分支和退化链为空。
    pub ordered_edges: Vec<OrientedIntersectionEdge>,
    /// 开放链起点；其他类型为 `None`。
    pub start_node: Option<IntersectionNodeId>,
    /// 开放链终点；其他类型为 `None`。
    pub end_node: Option<IntersectionNodeId>,
}

/// 面局部交线链构建错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceIntersectionChainError {
    /// 全局交线图无效。
    Graph(IntersectionGraphError),
    /// 边引用失效、重复或不属于指定面。
    InvalidEdgeSet,
    /// 输入边集合包含多个局部连通分量。
    Disconnected,
    /// 一条交边在指定操作数中没有唯一所属面。
    AmbiguousOperand,
}

impl fmt::Display for FaceIntersectionChainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Graph(error) => write!(formatter, "面局部交线图无效: {error}"),
            Self::InvalidEdgeSet => formatter.write_str("面局部交线边集合无效"),
            Self::Disconnected => formatter.write_str("面局部交线边集合不连通"),
            Self::AmbiguousOperand => formatter.write_str("交边在操作数中没有唯一所属面"),
        }
    }
}

/// 从一组属于同一面的边构造一个局部交线链。
pub fn build_face_intersection_chain(
    graph: &ExactIntersectionGraph,
    face: IntersectionFaceRef,
    edge_ids: &[IntersectionEdgeId],
) -> Result<FaceIntersectionChain, FaceIntersectionChainError> {
    graph
        .validate()
        .map_err(FaceIntersectionChainError::Graph)?;
    build_validated_face_intersection_chain(graph, face, edge_ids)
}

/// 从已经通过全图验证的边集合构造局部链。
///
/// 批量提取时禁止为每条局部链重复验证整张交线图；图有效性由调用方在批次入口保证。
pub(crate) fn build_validated_face_intersection_chain(
    graph: &ExactIntersectionGraph,
    face: IntersectionFaceRef,
    edge_ids: &[IntersectionEdgeId],
) -> Result<FaceIntersectionChain, FaceIntersectionChainError> {
    if edge_ids.is_empty() {
        return Err(FaceIntersectionChainError::InvalidEdgeSet);
    }
    let mut nodes = Vec::<(IntersectionNodeId, usize)>::new();
    for (index, edge_id) in edge_ids.iter().copied().enumerate() {
        if edge_ids[..index].contains(&edge_id) {
            return Err(FaceIntersectionChainError::InvalidEdgeSet);
        }
        let edge = graph
            .edges
            .get(edge_id.0)
            .ok_or(FaceIntersectionChainError::InvalidEdgeSet)?;
        if edge.first_face != face && edge.second_face != face {
            return Err(FaceIntersectionChainError::InvalidEdgeSet);
        }
        add_degree(
            &mut nodes,
            edge.start,
            if edge.start == edge.end { 2 } else { 1 },
        );
        if edge.start != edge.end {
            add_degree(&mut nodes, edge.end, 1);
        }
    }
    if connected_edges(graph, edge_ids).len() != edge_ids.len() {
        return Err(FaceIntersectionChainError::Disconnected);
    }
    nodes.sort_by_key(|item| item.0.0);
    let endpoints = nodes
        .iter()
        .filter(|item| item.1 == 1)
        .map(|item| item.0)
        .collect::<Vec<_>>();
    let kind = if nodes.iter().any(|item| item.1 > 2) {
        IntersectionComponentKind::Junction
    } else if endpoints.is_empty() && nodes.iter().all(|item| item.1 == 2) {
        IntersectionComponentKind::ClosedLoop
    } else if endpoints.len() == 2 && nodes.iter().all(|item| item.1 == 1 || item.1 == 2) {
        IntersectionComponentKind::OpenChain
    } else {
        IntersectionComponentKind::Degenerate
    };
    let (ordered_edges, start_node, end_node) = match kind {
        IntersectionComponentKind::OpenChain => {
            let ordered = order_chain(graph, edge_ids, endpoints[0], Some(endpoints[1]))?;
            (ordered, Some(endpoints[0]), Some(endpoints[1]))
        }
        IntersectionComponentKind::ClosedLoop => {
            let seed = *edge_ids
                .iter()
                .min_by_key(|edge_id| edge_id.0)
                .ok_or(FaceIntersectionChainError::InvalidEdgeSet)?;
            (order_closed_chain(graph, edge_ids, seed)?, None, None)
        }
        _ => (Vec::new(), None, None),
    };
    Ok(FaceIntersectionChain {
        face,
        kind,
        nodes: nodes.into_iter().map(|item| item.0).collect(),
        edges: edge_ids.to_vec(),
        ordered_edges,
        start_node,
        end_node,
    })
}

/// 按指定操作数提取每张面的全部局部交线链。
pub fn extract_operand_face_chains(
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
) -> Result<Vec<FaceIntersectionChain>, FaceIntersectionChainError> {
    graph
        .validate()
        .map_err(FaceIntersectionChainError::Graph)?;
    let mut grouped = Vec::<(IntersectionFaceRef, Vec<IntersectionEdgeId>)>::new();
    for edge in &graph.edges {
        let matches = [edge.first_face, edge.second_face]
            .into_iter()
            .filter(|face| face.operand == operand)
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(FaceIntersectionChainError::AmbiguousOperand);
        }
        if let Some(group) = grouped.iter_mut().find(|group| group.0 == matches[0]) {
            group.1.push(edge.id);
        } else {
            grouped.push((matches[0], alloc::vec![edge.id]));
        }
    }
    let mut result = Vec::new();
    for (face, edges) in grouped {
        for component in strand_partition::partition_face_strands(graph, face, &edges)? {
            result.push(build_validated_face_intersection_chain(
                graph, face, &component,
            )?);
        }
    }
    result.sort_by_key(|chain| (chain.face.face_id.0, chain.edges[0].0));
    Ok(result)
}

fn remaining_with_seed(
    graph: &ExactIntersectionGraph,
    remaining: &[IntersectionEdgeId],
    seed: IntersectionEdgeId,
) -> Vec<IntersectionEdgeId> {
    let mut component = alloc::vec![seed];
    let mut changed = true;
    while changed {
        changed = false;
        for edge_id in remaining {
            if component.contains(edge_id) {
                continue;
            }
            let edge = &graph.edges[edge_id.0];
            if component.iter().any(|current| {
                let other = &graph.edges[current.0];
                edge.start == other.start
                    || edge.start == other.end
                    || edge.end == other.start
                    || edge.end == other.end
            }) {
                component.push(*edge_id);
                changed = true;
            }
        }
    }
    component
}

fn connected_edges(
    graph: &ExactIntersectionGraph,
    edge_ids: &[IntersectionEdgeId],
) -> Vec<IntersectionEdgeId> {
    let Some(seed) = edge_ids.first().copied() else {
        return Vec::new();
    };
    remaining_with_seed(graph, edge_ids, seed)
}

fn add_degree(
    nodes: &mut Vec<(IntersectionNodeId, usize)>,
    node: IntersectionNodeId,
    value: usize,
) {
    if let Some(item) = nodes.iter_mut().find(|item| item.0 == node) {
        item.1 += value;
    } else {
        nodes.push((node, value));
    }
}

fn order_chain(
    graph: &ExactIntersectionGraph,
    edge_ids: &[IntersectionEdgeId],
    start: IntersectionNodeId,
    expected_end: Option<IntersectionNodeId>,
) -> Result<Vec<OrientedIntersectionEdge>, FaceIntersectionChainError> {
    let mut current = start;
    let mut result = Vec::with_capacity(edge_ids.len());
    while result.len() < edge_ids.len() {
        let candidates = edge_ids
            .iter()
            .copied()
            .filter(|edge_id| {
                !result
                    .iter()
                    .any(|item: &OrientedIntersectionEdge| item.edge_id == *edge_id)
                    && {
                        let edge = &graph.edges[edge_id.0];
                        edge.start == current || edge.end == current
                    }
            })
            .collect::<Vec<_>>();
        if candidates.len() != 1 {
            return Err(FaceIntersectionChainError::InvalidEdgeSet);
        }
        let edge_id = candidates[0];
        let edge = &graph.edges[edge_id.0];
        let forward = edge.start == current;
        current = if forward { edge.end } else { edge.start };
        result.push(OrientedIntersectionEdge { edge_id, forward });
    }
    if expected_end.is_some_and(|end| current != end) {
        return Err(FaceIntersectionChainError::InvalidEdgeSet);
    }
    Ok(result)
}

fn order_closed_chain(
    graph: &ExactIntersectionGraph,
    edge_ids: &[IntersectionEdgeId],
    seed: IntersectionEdgeId,
) -> Result<Vec<OrientedIntersectionEdge>, FaceIntersectionChainError> {
    let seed_edge = graph
        .edges
        .get(seed.0)
        .ok_or(FaceIntersectionChainError::InvalidEdgeSet)?;
    let start = seed_edge.start;
    let mut current = seed_edge.end;
    let mut result = alloc::vec![OrientedIntersectionEdge {
        edge_id: seed,
        forward: true
    }];
    while result.len() < edge_ids.len() {
        let candidates = edge_ids
            .iter()
            .copied()
            .filter(|edge_id| {
                !result.iter().any(|item| item.edge_id == *edge_id) && {
                    let edge = &graph.edges[edge_id.0];
                    edge.start == current || edge.end == current
                }
            })
            .collect::<Vec<_>>();
        if candidates.len() != 1 {
            return Err(FaceIntersectionChainError::InvalidEdgeSet);
        }
        let edge_id = candidates[0];
        let edge = &graph.edges[edge_id.0];
        let forward = edge.start == current;
        current = if forward { edge.end } else { edge.start };
        result.push(OrientedIntersectionEdge { edge_id, forward });
    }
    if current != start {
        return Err(FaceIntersectionChainError::InvalidEdgeSet);
    }
    Ok(result)
}
