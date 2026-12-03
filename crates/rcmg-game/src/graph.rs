//! 图算法模块
//!
//! 提供寻路、导航、图生成等算法

extern crate alloc;
use crate::Vec3;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// 图节点
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

/// 图边
#[derive(Debug, Clone)]
pub struct Edge {
    pub from: NodeId,
    pub to: NodeId,
    pub cost: f32,
}

/// 图结构
#[derive(Debug, Clone)]
pub struct Graph {
    pub nodes: Vec<Vec3>,
    pub edges: Vec<Vec<(NodeId, f32)>>, // 邻接表：(目标节点, 代价)
}

impl Graph {
    /// 创建新图
    pub fn new(num_nodes: usize) -> Self {
        Self {
            nodes: vec![Vec3::ZERO; num_nodes],
            edges: vec![Vec::new(); num_nodes],
        }
    }

    /// 添加边
    pub fn add_edge(&mut self, from: NodeId, to: NodeId, cost: f32) {
        self.edges[from.0].push((to, cost));
    }

    /// 添加双向边
    pub fn add_bidirectional_edge(&mut self, a: NodeId, b: NodeId, cost: f32) {
        self.add_edge(a, b, cost);
        self.add_edge(b, a, cost);
    }

    /// 获取邻居
    pub fn neighbors(&self, node: NodeId) -> &[(NodeId, f32)] {
        &self.edges[node.0]
    }
}

/// A* 寻路
pub mod astar {
    use super::*;
    use alloc::collections::BinaryHeap;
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
    pub fn find_path<F>(
        graph: &Graph,
        start: NodeId,
        goal: NodeId,
        heuristic: F,
    ) -> Option<Vec<NodeId>>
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
}

/// Dijkstra 最短路径
pub mod dijkstra {
    use super::*;
    use alloc::collections::BinaryHeap;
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
}

/// Flow Field（流场寻路）
pub mod flow_field {
    use super::*;

    /// 流场（每个单元格指向目标的方向）
    pub struct FlowField {
        pub width: usize,
        pub height: usize,
        pub directions: Vec<Option<(i32, i32)>>, // (dx, dy)
    }

    impl FlowField {
        /// 生成流场
        ///
        /// # 参数
        ///
        /// - `width`, `height`: 网格尺寸
        /// - `goal`: 目标位置
        /// - `obstacles`: 障碍物位置
        pub fn generate(
            width: usize,
            height: usize,
            goal: (usize, usize),
            obstacles: &[(usize, usize)],
        ) -> Self {
            let mut distances = vec![f32::INFINITY; width * height];
            let mut directions = vec![None; width * height];

            // 标记障碍物
            for &(x, y) in obstacles {
                distances[y * width + x] = -1.0; // 使用负数标记障碍物
            }

            // BFS 计算距离场
            let mut queue = VecDeque::new();
            distances[goal.1 * width + goal.0] = 0.0;
            queue.push_back(goal);

            while let Some((x, y)) = queue.pop_front() {
                let current_dist = distances[y * width + x];

                // 检查四个方向
                let neighbors = [
                    (x.wrapping_sub(1), y),
                    (x + 1, y),
                    (x, y.wrapping_sub(1)),
                    (x, y + 1),
                ];

                for &(nx, ny) in &neighbors {
                    if nx >= width || ny >= height {
                        continue;
                    }

                    let idx = ny * width + nx;
                    if distances[idx] == -1.0 {
                        continue; // 障碍物
                    }

                    let new_dist = current_dist + 1.0;
                    if new_dist < distances[idx] {
                        distances[idx] = new_dist;
                        queue.push_back((nx, ny));
                    }
                }
            }

            // 计算流场方向
            for y in 0..height {
                for x in 0..width {
                    let idx = y * width + x;
                    if distances[idx] == -1.0 || distances[idx] == 0.0 {
                        continue;
                    }

                    let mut best_dir = None;
                    let mut best_dist = distances[idx];

                    let neighbors = [
                        ((x.wrapping_sub(1), y), (-1, 0)),
                        ((x + 1, y), (1, 0)),
                        ((x, y.wrapping_sub(1)), (0, -1)),
                        ((x, y + 1), (0, 1)),
                    ];

                    for &((nx, ny), dir) in &neighbors {
                        if nx >= width || ny >= height {
                            continue;
                        }

                        let neighbor_dist = distances[ny * width + nx];
                        if neighbor_dist >= 0.0 && neighbor_dist < best_dist {
                            best_dist = neighbor_dist;
                            best_dir = Some(dir);
                        }
                    }

                    directions[idx] = best_dir;
                }
            }

            Self {
                width,
                height,
                directions,
            }
        }

        /// 获取位置的流场方向
        pub fn get_direction(&self, x: usize, y: usize) -> Option<(i32, i32)> {
            self.directions[y * self.width + x]
        }
    }
}

/// 最小生成树（Minimum Spanning Tree）
pub mod mst {
    use super::*;

    /// Kruskal 算法生成最小生成树
    pub fn kruskal(graph: &Graph) -> Vec<Edge> {
        let mut edges = Vec::new();

        // 收集所有边
        for (from_idx, neighbors) in graph.edges.iter().enumerate() {
            for &(to, cost) in neighbors {
                edges.push(Edge {
                    from: NodeId(from_idx),
                    to,
                    cost,
                });
            }
        }

        // 按代价排序
        edges.sort_by(|a, b| a.cost.partial_cmp(&b.cost).unwrap());

        // 并查集
        let mut parent: Vec<usize> = (0..graph.nodes.len()).collect();
        let mut rank = vec![0; graph.nodes.len()];

        fn find(parent: &mut [usize], x: usize) -> usize {
            if parent[x] != x {
                parent[x] = find(parent, parent[x]);
            }
            parent[x]
        }

        fn union(parent: &mut [usize], rank: &mut [usize], x: usize, y: usize) -> bool {
            let root_x = find(parent, x);
            let root_y = find(parent, y);

            if root_x == root_y {
                return false;
            }

            if rank[root_x] < rank[root_y] {
                parent[root_x] = root_y;
            } else if rank[root_x] > rank[root_y] {
                parent[root_y] = root_x;
            } else {
                parent[root_y] = root_x;
                rank[root_x] += 1;
            }

            true
        }

        let mut mst_edges = Vec::new();

        for edge in edges {
            if union(&mut parent, &mut rank, edge.from.0, edge.to.0) {
                mst_edges.push(edge);
            }
        }

        mst_edges
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_creation() {
        let mut graph = Graph::new(5);
        graph.add_edge(NodeId(0), NodeId(1), 1.0);
        assert_eq!(graph.neighbors(NodeId(0)).len(), 1);
    }

    #[test]
    fn test_astar() {
        let mut graph = Graph::new(4);
        graph.nodes[0] = Vec3::new(0.0, 0.0, 0.0);
        graph.nodes[1] = Vec3::new(1.0, 0.0, 0.0);
        graph.nodes[2] = Vec3::new(1.0, 1.0, 0.0);
        graph.nodes[3] = Vec3::new(0.0, 1.0, 0.0);

        graph.add_bidirectional_edge(NodeId(0), NodeId(1), 1.0);
        graph.add_bidirectional_edge(NodeId(1), NodeId(2), 1.0);
        graph.add_bidirectional_edge(NodeId(2), NodeId(3), 1.0);

        let path = astar::find_path(&graph, NodeId(0), NodeId(3), |a, b| {
            astar::euclidean_heuristic(&graph, a, b)
        });

        assert!(path.is_some());
    }

    #[test]
    fn test_dijkstra() {
        let mut graph = Graph::new(3);
        graph.add_bidirectional_edge(NodeId(0), NodeId(1), 1.0);
        graph.add_bidirectional_edge(NodeId(1), NodeId(2), 2.0);

        let (distances, _) = dijkstra::shortest_paths(&graph, NodeId(0));
        assert_eq!(distances[2], 3.0);
    }

    #[test]
    fn test_flow_field() {
        let field = flow_field::FlowField::generate(10, 10, (5, 5), &[]);
        assert!(field.get_direction(0, 0).is_some());
    }
}
