//! 规划模块
//!
//! 提供路径搜索、轨迹规划等算法。

use alloc::collections::BinaryHeap;
use alloc::{vec, vec::Vec};
use core::cmp::Ordering;
use rcmg_core::XYZ;

/// 路径点
#[derive(Debug, Clone, Copy)]
pub struct Waypoint {
    /// 位置
    pub position: XYZ<f64>,
    /// 速度
    pub velocity: f64,
    /// 加速度
    pub acceleration: f64,
}

impl Waypoint {
    /// 创建新路径点
    pub fn new(position: XYZ<f64>, velocity: f64, acceleration: f64) -> Self {
        Self {
            position,
            velocity,
            acceleration,
        }
    }
}

/// 栅格地图
#[derive(Debug, Clone)]
pub struct GridMap {
    /// 宽度（格子数）
    pub width: usize,
    /// 高度（格子数）
    pub height: usize,
    /// 分辨率（米/格子）
    pub resolution: f64,
    /// 原点
    pub origin: XYZ<f64>,
    /// 数据（true = 占用，false = 空闲）
    data: Vec<bool>,
}

impl GridMap {
    /// 创建新栅格地图
    pub fn new(width: usize, height: usize, resolution: f64, origin: XYZ<f64>) -> Self {
        Self {
            width,
            height,
            resolution,
            origin,
            data: vec![false; width * height],
        }
    }

    /// 设置格子状态
    pub fn set_cell(&mut self, x: usize, y: usize, occupied: bool) {
        if x < self.width && y < self.height {
            self.data[y * self.width + x] = occupied;
        }
    }

    /// 获取格子状态
    pub fn get_cell(&self, x: usize, y: usize) -> bool {
        if x < self.width && y < self.height {
            self.data[y * self.width + x]
        } else {
            true // 边界视为占用
        }
    }

    /// 世界坐标转栅格坐标
    pub fn world_to_grid(&self, world_pos: &XYZ<f64>) -> (usize, usize) {
        let x = ((world_pos.x - self.origin.x) / self.resolution) as usize;
        let y = ((world_pos.y - self.origin.y) / self.resolution) as usize;
        (x, y)
    }

    /// 栅格坐标转世界坐标
    pub fn grid_to_world(&self, grid_x: usize, grid_y: usize) -> XYZ<f64> {
        let x = self.origin.x + (grid_x as f64 + 0.5) * self.resolution;
        let y = self.origin.y + (grid_y as f64 + 0.5) * self.resolution;
        XYZ::new(x, y, 0.0)
    }
}

/// A* 节点
#[derive(Debug, Clone, Copy)]
struct AStarNode {
    x: usize,
    y: usize,
    g_cost: f64, // 从起点到当前节点的代价
    h_cost: f64, // 从当前节点到终点的启发式代价
}

impl AStarNode {
    fn f_cost(&self) -> f64 {
        self.g_cost + self.h_cost
    }
}

impl PartialEq for AStarNode {
    fn eq(&self, other: &Self) -> bool {
        self.f_cost() == other.f_cost()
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
            .f_cost()
            .partial_cmp(&self.f_cost())
            .unwrap_or(Ordering::Equal)
    }
}

/// A* 路径规划器
pub struct AStarPlanner {
    /// 栅格地图
    pub map: GridMap,
}

impl AStarPlanner {
    /// 创建新的 A* 规划器
    pub fn new(map: GridMap) -> Self {
        Self { map }
    }

    /// 规划路径
    ///
    /// 返回路径点列表（栅格坐标）
    pub fn plan(&self, start: (usize, usize), goal: (usize, usize)) -> Option<Vec<(usize, usize)>> {
        if self.map.get_cell(start.0, start.1) || self.map.get_cell(goal.0, goal.1) {
            return None; // 起点或终点被占用
        }

        let mut open_set = BinaryHeap::new();
        let mut came_from = vec![None; self.map.width * self.map.height];
        let mut g_score = vec![f64::INFINITY; self.map.width * self.map.height];

        let start_idx = start.1 * self.map.width + start.0;
        g_score[start_idx] = 0.0;

        open_set.push(AStarNode {
            x: start.0,
            y: start.1,
            g_cost: 0.0,
            h_cost: self.heuristic(start, goal),
        });

        while let Some(current) = open_set.pop() {
            if current.x == goal.0 && current.y == goal.1 {
                return Some(self.reconstruct_path(&came_from, start, goal));
            }

            let current_idx = current.y * self.map.width + current.x;

            // 检查 8 个邻居
            for (dx, dy) in &[
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (-1, 1),
                (1, -1),
                (1, 1),
            ] {
                let nx = current.x as i32 + dx;
                let ny = current.y as i32 + dy;

                if nx < 0 || ny < 0 || nx >= self.map.width as i32 || ny >= self.map.height as i32 {
                    continue;
                }

                let nx = nx as usize;
                let ny = ny as usize;

                if self.map.get_cell(nx, ny) {
                    continue; // 被占用
                }

                let neighbor_idx = ny * self.map.width + nx;
                let move_cost = if dx.abs() + dy.abs() == 2 { 1.414 } else { 1.0 };
                let tentative_g = g_score[current_idx] + move_cost;

                if tentative_g < g_score[neighbor_idx] {
                    came_from[neighbor_idx] = Some((current.x, current.y));
                    g_score[neighbor_idx] = tentative_g;

                    open_set.push(AStarNode {
                        x: nx,
                        y: ny,
                        g_cost: tentative_g,
                        h_cost: self.heuristic((nx, ny), goal),
                    });
                }
            }
        }

        None // 未找到路径
    }

    fn heuristic(&self, a: (usize, usize), b: (usize, usize)) -> f64 {
        let dx = (a.0 as f64 - b.0 as f64).abs();
        let dy = (a.1 as f64 - b.1 as f64).abs();
        dx + dy // 曼哈顿距离
    }

    fn reconstruct_path(
        &self,
        came_from: &[Option<(usize, usize)>],
        start: (usize, usize),
        goal: (usize, usize),
    ) -> Vec<(usize, usize)> {
        let mut path = Vec::new();
        let mut current = goal;

        while current != start {
            path.push(current);
            let idx = current.1 * self.map.width + current.0;
            if let Some(prev) = came_from[idx] {
                current = prev;
            } else {
                break;
            }
        }

        path.push(start);
        path.reverse();
        path
    }
}

/// Hybrid A* 节点（考虑车辆运动学）
#[derive(Debug, Clone, Copy)]
struct HybridAStarNode {
    x: f64,      // 连续 x 坐标
    y: f64,      // 连续 y 坐标
    theta: f64,  // 航向角（弧度）
    g_cost: f64, // 从起点到当前节点的代价
    h_cost: f64, // 启发式代价
}

impl HybridAStarNode {
    fn f_cost(&self) -> f64 {
        self.g_cost + self.h_cost
    }

    /// 离散化到栅格
    fn discretize(&self, resolution: f64, theta_bins: usize) -> (usize, usize, usize) {
        let grid_x = (self.x / resolution) as usize;
        let grid_y = (self.y / resolution) as usize;
        let theta_normalized = (self.theta + core::f64::consts::PI) % (2.0 * core::f64::consts::PI);
        let theta_idx =
            ((theta_normalized / (2.0 * core::f64::consts::PI)) * theta_bins as f64) as usize;
        (grid_x, grid_y, theta_idx.min(theta_bins - 1))
    }
}

impl PartialEq for HybridAStarNode {
    fn eq(&self, other: &Self) -> bool {
        self.f_cost() == other.f_cost()
    }
}

impl Eq for HybridAStarNode {}

impl PartialOrd for HybridAStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HybridAStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_cost()
            .partial_cmp(&self.f_cost())
            .unwrap_or(Ordering::Equal)
    }
}

/// Hybrid A* 路径规划器（考虑车辆运动学约束）
pub struct HybridAStarPlanner {
    /// 栅格地图
    pub map: GridMap,
    /// 车辆轴距
    pub wheelbase: f64,
    /// 最大转向角（弧度）
    pub max_steering_angle: f64,
    /// 步长
    pub step_size: f64,
    /// 航向角离散化数量
    pub theta_bins: usize,
}

impl HybridAStarPlanner {
    /// 创建新的 Hybrid A* 规划器
    pub fn new(map: GridMap, wheelbase: f64, max_steering_angle: f64) -> Self {
        Self {
            map,
            wheelbase,
            max_steering_angle,
            step_size: 1.0,
            theta_bins: 72, // 5 度分辨率
        }
    }

    /// 规划路径
    pub fn plan(
        &self,
        start: (f64, f64, f64),
        goal: (f64, f64, f64),
    ) -> Option<Vec<(f64, f64, f64)>> {
        let mut open_set = BinaryHeap::new();
        let state_space_size = self.map.width * self.map.height * self.theta_bins;
        let mut came_from = vec![None; state_space_size];
        let mut g_score = vec![f64::INFINITY; state_space_size];

        let start_node = HybridAStarNode {
            x: start.0,
            y: start.1,
            theta: start.2,
            g_cost: 0.0,
            h_cost: self.heuristic(start, goal),
        };

        let start_idx = self.state_to_index(&start_node);
        g_score[start_idx] = 0.0;
        open_set.push(start_node);

        while let Some(current) = open_set.pop() {
            // 检查是否到达目标
            if self.is_goal(&current, goal) {
                return Some(self.reconstruct_path(&came_from, start, current));
            }

            let _current_idx = self.state_to_index(&current);

            // 生成后继节点（不同转向角）
            for steering in &[-self.max_steering_angle, 0.0, self.max_steering_angle] {
                if let Some(neighbor) = self.apply_motion(&current, *steering) {
                    // 检查碰撞
                    if self.is_collision(&neighbor) {
                        continue;
                    }

                    let neighbor_idx = self.state_to_index(&neighbor);
                    let tentative_g = current.g_cost + self.step_size;

                    if tentative_g < g_score[neighbor_idx] {
                        came_from[neighbor_idx] = Some(current);
                        g_score[neighbor_idx] = tentative_g;

                        let neighbor_node = HybridAStarNode {
                            x: neighbor.x,
                            y: neighbor.y,
                            theta: neighbor.theta,
                            g_cost: tentative_g,
                            h_cost: self.heuristic((neighbor.x, neighbor.y, neighbor.theta), goal),
                        };

                        open_set.push(neighbor_node);
                    }
                }
            }
        }

        None
    }

    /// 应用运动模型（自行车模型）
    fn apply_motion(&self, node: &HybridAStarNode, steering: f64) -> Option<HybridAStarNode> {
        let dt = self.step_size;
        let v = 1.0; // 假设恒定速度

        let new_x = node.x + v * node.theta.cos() * dt;
        let new_y = node.y + v * node.theta.sin() * dt;
        let new_theta = node.theta + (v / self.wheelbase) * steering.tan() * dt;

        // 归一化角度到 [-π, π]
        let normalized_theta = ((new_theta + core::f64::consts::PI)
            % (2.0 * core::f64::consts::PI))
            - core::f64::consts::PI;

        Some(HybridAStarNode {
            x: new_x,
            y: new_y,
            theta: normalized_theta,
            g_cost: 0.0,
            h_cost: 0.0,
        })
    }

    /// 检查碰撞
    fn is_collision(&self, node: &HybridAStarNode) -> bool {
        let (grid_x, grid_y, _) = node.discretize(self.map.resolution, self.theta_bins);
        self.map.get_cell(grid_x, grid_y)
    }

    /// 启发式函数（欧几里得距离）
    fn heuristic(&self, a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
        let dx = a.0 - b.0;
        let dy = a.1 - b.1;
        (dx * dx + dy * dy).sqrt()
    }

    /// 检查是否到达目标
    fn is_goal(&self, node: &HybridAStarNode, goal: (f64, f64, f64)) -> bool {
        let dx = node.x - goal.0;
        let dy = node.y - goal.1;
        let dist = (dx * dx + dy * dy).sqrt();
        let angle_diff = (node.theta - goal.2).abs();

        dist < self.map.resolution && angle_diff < 0.1
    }

    /// 状态到索引
    fn state_to_index(&self, node: &HybridAStarNode) -> usize {
        let (grid_x, grid_y, theta_idx) = node.discretize(self.map.resolution, self.theta_bins);
        (theta_idx * self.map.height + grid_y) * self.map.width + grid_x
    }

    /// 重建路径
    fn reconstruct_path(
        &self,
        came_from: &[Option<HybridAStarNode>],
        start: (f64, f64, f64),
        goal: HybridAStarNode,
    ) -> Vec<(f64, f64, f64)> {
        let mut path = Vec::new();
        let mut current = goal;

        loop {
            path.push((current.x, current.y, current.theta));

            let idx = self.state_to_index(&current);
            if let Some(prev) = came_from[idx] {
                if (prev.x - start.0).abs() < 1e-6 && (prev.y - start.1).abs() < 1e-6 {
                    path.push(start);
                    break;
                }
                current = prev;
            } else {
                break;
            }
        }

        path.reverse();
        path
    }
}

/// 轨迹规划器
pub struct TrajectoryPlanner {
    /// 最大速度
    pub max_velocity: f64,
    /// 最大加速度
    pub max_acceleration: f64,
}

impl TrajectoryPlanner {
    /// 创建新的轨迹规划器
    pub fn new(max_velocity: f64, max_acceleration: f64) -> Self {
        Self {
            max_velocity,
            max_acceleration,
        }
    }

    /// 生成轨迹
    ///
    /// 从路径点生成带速度和加速度的轨迹
    pub fn generate_trajectory(&self, path: &[(usize, usize)], map: &GridMap) -> Vec<Waypoint> {
        let mut trajectory = Vec::new();

        for &(x, y) in path {
            let position = map.grid_to_world(x, y);
            let waypoint = Waypoint::new(position, self.max_velocity, 0.0);
            trajectory.push(waypoint);
        }

        trajectory
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_waypoint_creation() {
        let wp = Waypoint::new(XYZ::new(1.0, 2.0, 0.0), 5.0, 1.0);
        assert!((wp.position.x - 1.0).abs() < 1e-10);
        assert!((wp.velocity - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_grid_map_creation() {
        let map = GridMap::new(10, 10, 0.5, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(map.width, 10);
        assert_eq!(map.height, 10);
        assert!(!map.get_cell(0, 0));
    }

    #[test]
    fn test_grid_map_set_get() {
        let mut map = GridMap::new(10, 10, 0.5, XYZ::new(0.0, 0.0, 0.0));
        map.set_cell(5, 5, true);
        assert!(map.get_cell(5, 5));
        assert!(!map.get_cell(4, 4));
    }

    #[test]
    fn test_grid_map_coordinate_conversion() {
        let map = GridMap::new(10, 10, 1.0, XYZ::new(0.0, 0.0, 0.0));

        let world_pos = XYZ::new(2.5, 3.5, 0.0);
        let (gx, gy) = map.world_to_grid(&world_pos);
        assert_eq!(gx, 2);
        assert_eq!(gy, 3);

        let world_back = map.grid_to_world(gx, gy);
        assert!((world_back.x - 2.5).abs() < 1e-10);
        assert!((world_back.y - 3.5).abs() < 1e-10);
    }

    #[test]
    fn test_astar_simple_path() {
        let map = GridMap::new(5, 5, 1.0, XYZ::new(0.0, 0.0, 0.0));
        let planner = AStarPlanner::new(map);

        let path = planner.plan((0, 0), (4, 4));
        assert!(path.is_some());

        let path = path.unwrap();
        assert_eq!(path[0], (0, 0));
        assert_eq!(path[path.len() - 1], (4, 4));
    }

    #[test]
    fn test_astar_with_obstacle() {
        let mut map = GridMap::new(5, 5, 1.0, XYZ::new(0.0, 0.0, 0.0));

        // 添加障碍物
        map.set_cell(2, 0, true);
        map.set_cell(2, 1, true);
        map.set_cell(2, 2, true);

        let planner = AStarPlanner::new(map);
        let path = planner.plan((0, 0), (4, 0));

        assert!(path.is_some());
    }

    #[test]
    fn test_trajectory_planner() {
        let planner = TrajectoryPlanner::new(10.0, 2.0);
        assert!((planner.max_velocity - 10.0).abs() < 1e-10);
        assert!((planner.max_acceleration - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_generate_trajectory() {
        let map = GridMap::new(5, 5, 1.0, XYZ::new(0.0, 0.0, 0.0));
        let planner = TrajectoryPlanner::new(10.0, 2.0);

        let path = vec![(0, 0), (1, 1), (2, 2)];
        let trajectory = planner.generate_trajectory(&path, &map);

        assert_eq!(trajectory.len(), 3);
        assert!((trajectory[0].velocity - 10.0).abs() < 1e-10);
    }

    #[test]
    fn test_hybrid_astar_node_discretize() {
        let node = HybridAStarNode {
            x: 2.5,
            y: 3.5,
            theta: 0.0,
            g_cost: 0.0,
            h_cost: 0.0,
        };

        let (grid_x, grid_y, _theta_idx) = node.discretize(1.0, 72);
        assert_eq!(grid_x, 2);
        assert_eq!(grid_y, 3);
    }

    #[test]
    fn test_hybrid_astar_planner_creation() {
        let map = GridMap::new(20, 20, 0.5, XYZ::new(0.0, 0.0, 0.0));
        let planner = HybridAStarPlanner::new(map, 2.5, 0.6);

        assert!((planner.wheelbase - 2.5).abs() < 1e-10);
        assert!((planner.max_steering_angle - 0.6).abs() < 1e-10);
        assert_eq!(planner.theta_bins, 72);
    }

    #[test]
    fn test_hybrid_astar_motion_model() {
        let map = GridMap::new(20, 20, 0.5, XYZ::new(0.0, 0.0, 0.0));
        let planner = HybridAStarPlanner::new(map, 2.5, 0.6);

        let node = HybridAStarNode {
            x: 5.0,
            y: 5.0,
            theta: 0.0,
            g_cost: 0.0,
            h_cost: 0.0,
        };

        // 直行
        let next = planner.apply_motion(&node, 0.0).unwrap();
        assert!((next.x - 6.0).abs() < 0.1);
        assert!((next.y - 5.0).abs() < 0.1);
        assert!(next.theta.abs() < 0.1);
    }

    #[test]
    fn test_hybrid_astar_simple_path() {
        let map = GridMap::new(20, 20, 0.5, XYZ::new(0.0, 0.0, 0.0));
        let planner = HybridAStarPlanner::new(map, 2.5, 0.6);

        let start = (1.0, 1.0, 0.0);
        let goal = (5.0, 5.0, 0.0);

        let path = planner.plan(start, goal);
        assert!(path.is_some());

        let path = path.unwrap();
        assert!(!path.is_empty());
    }
}
