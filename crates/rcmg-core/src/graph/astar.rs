//! 原astar图算法；归集前后保持计算、节点顺序与结果合同。
use super::*;
use alloc::collections::BinaryHeap;
use alloc::{vec, vec::Vec};
use core::cmp::Ordering;

#[derive(Debug, Clone)]
struct AStarNode {
    id: NodeId,
    g_cost: f32, // 从起点到当前节点的实际代价
    f_cost: f32, // g_cost + h_cost（启发式估计）
}

impl PartialEq for AStarNode {
    fn eq(&self, other: &Self) -> bool {
        self.f_cost == other.f_cost
    }
}

impl Eq for AStarNode {}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // 反转顺序，使 BinaryHeap 成为最小堆
        other
            .f_cost
            .partial_cmp(&self.f_cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| {
                other
                    .g_cost
                    .partial_cmp(&self.g_cost)
                    .unwrap_or(Ordering::Equal)
            })
    }
}

/// A* 寻路算法
///
/// # 参数
///
/// - `graph`: 图结构
/// - `start`: 起点
/// - `goal`: 终点
/// - `heuristic`: 启发式函数（估计从节点到目标的代价）
///
/// # 返回
///
/// 路径（节点 ID 列表），如果无法到达则返回 None
pub fn find_path<F>(graph: &Graph, start: NodeId, goal: NodeId, heuristic: F) -> Option<Vec<NodeId>>
where
    F: Fn(NodeId, NodeId) -> f32,
{
    let mut open_set = BinaryHeap::new();
    let mut came_from = vec![None; graph.nodes.len()];
    let mut g_costs = vec![f32::INFINITY; graph.nodes.len()];

    g_costs[start.0] = 0.0;
    open_set.push(AStarNode {
        id: start,
        g_cost: 0.0,
        f_cost: heuristic(start, goal),
    });

    while let Some(current) = open_set.pop() {
        if current.id == goal {
            // 重建路径
            let mut path = Vec::new();
            let mut current_id = goal;
            path.push(current_id);

            while let Some(prev) = came_from[current_id.0] {
                path.push(prev);
                current_id = prev;
            }

            path.reverse();
            return Some(path);
        }

        for &(neighbor, edge_cost) in graph.neighbors(current.id) {
            let tentative_g = g_costs[current.id.0] + edge_cost;

            if tentative_g < g_costs[neighbor.0] {
                came_from[neighbor.0] = Some(current.id);
                g_costs[neighbor.0] = tentative_g;

                let f_cost = tentative_g + heuristic(neighbor, goal);
                open_set.push(AStarNode {
                    id: neighbor,
                    g_cost: tentative_g,
                    f_cost,
                });
            }
        }
    }

    None
}

/// 欧几里得距离启发式
pub fn euclidean_heuristic(graph: &Graph, a: NodeId, b: NodeId) -> f32 {
    (graph.nodes[a.0] - graph.nodes[b.0]).length()
}

/// 曼哈顿距离启发式
pub fn manhattan_heuristic(graph: &Graph, a: NodeId, b: NodeId) -> f32 {
    let diff = graph.nodes[a.0] - graph.nodes[b.0];
    diff.x.abs() + diff.y.abs() + diff.z.abs()
}
