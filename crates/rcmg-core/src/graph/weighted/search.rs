//! 复用 RCMG 搜索；对任意代价默认零启发式，保证不会高估最优路径。
use super::{GraphError, WeightedGraph};
use crate::graph::{NodeId, astar, dijkstra};
use alloc::{vec, vec::Vec};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// 同一图接口的搜索策略；A* 的零启发式适用于传送、物流与非距离权重。
#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum GraphSearch {
    #[default]
    /// 无启发式的Dijkstra搜索。
    Dijkstra,
    /// 零启发式A*，适用于任意合法非距离代价。
    AStar,
}

/// 最短路径及代价；没有路径返回 None，零长度路径包含起点且代价为零。
#[cfg_attr(feature = "serde", derive(Serialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct ShortestPath {
    /// 保留原稠密节点序号的最短路径。
    pub nodes: Vec<NodeId>,
    /// 同一调用场景的非负代价；不假设是距离。
    pub cost: f32,
}

/// 查询单源距离；不可达项显式为 None，避免把 Infinity 写入 JSON。
pub fn distances(graph: &WeightedGraph, start: NodeId) -> Result<Vec<Option<f32>>, GraphError> {
    graph.validate_node(start)?;
    let (distances, _) = dijkstra::shortest_paths(&graph.graph, start);
    Ok(distances
        .into_iter()
        .map(|cost| cost.is_finite().then_some(cost))
        .collect())
}

/// 查询有向最短路径；输入同样可用于导航点、任务图或运输网络，不拥有世界状态。
pub fn shortest_path(
    graph: &WeightedGraph,
    start: NodeId,
    goal: NodeId,
    algorithm: GraphSearch,
) -> Result<Option<ShortestPath>, GraphError> {
    graph.validate_node(start)?;
    graph.validate_node(goal)?;
    let nodes = match algorithm {
        GraphSearch::AStar => astar::find_path(&graph.graph, start, goal, |_, _| 0.0),
        GraphSearch::Dijkstra => {
            let (costs, previous) = dijkstra::shortest_paths(&graph.graph, start);
            if !costs[goal.0].is_finite() {
                return Ok(None);
            }
            let mut path = vec![goal];
            let mut current = goal.0;
            while let Some(parent) = previous[current] {
                path.push(parent);
                current = parent.0;
            }
            path.reverse();
            Some(path)
        }
    };
    Ok(nodes.map(|nodes| {
        let cost = nodes
            .windows(2)
            .map(|pair| {
                graph
                    .graph
                    .neighbors(pair[0])
                    .iter()
                    .filter(|(target, _)| *target == pair[1])
                    .map(|(_, cost)| *cost)
                    .fold(f32::INFINITY, f32::min)
            })
            .sum();
        ShortestPath { nodes, cost }
    }))
}
