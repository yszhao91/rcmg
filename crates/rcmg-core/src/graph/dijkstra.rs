//! 原dijkstra图算法；归集前后保持计算、节点顺序与结果合同。
use super::*;
use alloc::collections::BinaryHeap;
use alloc::{vec, vec::Vec};
use core::cmp::Ordering;

#[derive(Debug, Clone)]
struct DijkstraNode {
    id: NodeId,
    cost: f32,
}

impl PartialEq for DijkstraNode {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl Eq for DijkstraNode {}

impl PartialOrd for DijkstraNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DijkstraNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
    }
}

/// Dijkstra 算法（单源最短路径）
///
/// # 返回
///
/// (距离数组, 前驱数组)
pub fn shortest_paths(graph: &Graph, start: NodeId) -> (Vec<f32>, Vec<Option<NodeId>>) {
    let mut distances = vec![f32::INFINITY; graph.nodes.len()];
    let mut predecessors = vec![None; graph.nodes.len()];
    let mut open_set = BinaryHeap::new();

    distances[start.0] = 0.0;
    open_set.push(DijkstraNode {
        id: start,
        cost: 0.0,
    });

    while let Some(current) = open_set.pop() {
        if current.cost > distances[current.id.0] {
            continue;
        }

        for &(neighbor, edge_cost) in graph.neighbors(current.id) {
            let new_cost = distances[current.id.0] + edge_cost;

            if new_cost < distances[neighbor.0] {
                distances[neighbor.0] = new_cost;
                predecessors[neighbor.0] = Some(current.id);
                open_set.push(DijkstraNode {
                    id: neighbor,
                    cost: new_cost,
                });
            }
        }
    }

    (distances, predecessors)
}

/// 重建从起点到目标的路径
pub fn reconstruct_path(predecessors: &[Option<NodeId>], goal: NodeId) -> Option<Vec<NodeId>> {
    let mut path = Vec::new();
    let mut current = goal;

    path.push(current);

    while let Some(prev) = predecessors[current.0] {
        path.push(prev);
        current = prev;
    }

    if path.len() == 1 {
        return None;
    }

    path.reverse();
    Some(path)
}
