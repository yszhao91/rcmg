//! 路径规划算法
//!
//! 提供 RRT（快速随机树）、RRT* 等路径规划算法。

use alloc::vec::Vec;

/// 路径规划配置
#[derive(Debug, Clone)]
pub struct PlannerConfig {
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 步长
    pub step_size: f64,
    /// 目标容差
    pub goal_tolerance: f64,
    /// 目标采样概率
    pub goal_sample_rate: f64,
}

impl Default for PlannerConfig {
    fn default() -> Self {
        Self {
            max_iterations: 5000,
            step_size: 0.5,
            goal_tolerance: 0.1,
            goal_sample_rate: 0.1,
        }
    }
}

/// RRT 树节点
#[derive(Debug, Clone)]
struct RRTNode {
    /// 配置空间位置
    config: Vec<f64>,
    /// 父节点索引
    parent: Option<usize>,
    /// 从根节点到此节点的代价
    cost: f64,
}

/// RRT 路径规划器
pub struct RRTPlanner {
    /// 配置
    config: PlannerConfig,
    /// 树节点
    nodes: Vec<RRTNode>,
    /// 配置空间维度
    dim: usize,
    /// 配置空间下界
    lower_bounds: Vec<f64>,
    /// 配置空间上界
    upper_bounds: Vec<f64>,
}

impl RRTPlanner {
    /// 创建新的 RRT 规划器
    pub fn new(dim: usize, lower_bounds: Vec<f64>, upper_bounds: Vec<f64>) -> Self {
        assert_eq!(lower_bounds.len(), dim);
        assert_eq!(upper_bounds.len(), dim);

        Self {
            config: PlannerConfig::default(),
            nodes: Vec::new(),
            dim,
            lower_bounds,
            upper_bounds,
        }
    }

    /// 设置配置
    pub fn with_config(mut self, config: PlannerConfig) -> Self {
        self.config = config;
        self
    }

    /// 规划路径
    pub fn plan<F>(&mut self, start: &[f64], goal: &[f64], is_valid: F) -> Option<Vec<Vec<f64>>>
    where
        F: Fn(&[f64]) -> bool,
    {
        assert_eq!(start.len(), self.dim);
        assert_eq!(goal.len(), self.dim);

        // 初始化树
        self.nodes.clear();
        self.nodes.push(RRTNode {
            config: start.to_vec(),
            parent: None,
            cost: 0.0,
        });

        // RRT 主循环
        for _ in 0..self.config.max_iterations {
            // 采样随机配置
            let random_config = if self.random_f64() < self.config.goal_sample_rate {
                goal.to_vec()
            } else {
                self.sample_random_config()
            };

            // 找到最近节点
            let nearest_idx = self.find_nearest(&random_config);
            let nearest = &self.nodes[nearest_idx];

            // 向随机配置扩展
            let new_config = self.steer(&nearest.config, &random_config);

            // 检查新配置是否有效
            if !is_valid(&new_config) {
                continue;
            }

            // 检查路径是否无碰撞
            if !self.is_path_valid(&nearest.config, &new_config, &is_valid) {
                continue;
            }

            // 添加新节点
            let new_cost = nearest.cost + self.distance(&nearest.config, &new_config);
            self.nodes.push(RRTNode {
                config: new_config.clone(),
                parent: Some(nearest_idx),
                cost: new_cost,
            });

            // 检查是否到达目标
            if self.distance(&new_config, goal) < self.config.goal_tolerance {
                return Some(self.extract_path(self.nodes.len() - 1));
            }
        }

        None
    }

    /// 采样随机配置
    fn sample_random_config(&self) -> Vec<f64> {
        (0..self.dim)
            .map(|i| {
                let range = self.upper_bounds[i] - self.lower_bounds[i];
                self.lower_bounds[i] + self.random_f64() * range
            })
            .collect()
    }

    /// 找到最近节点
    fn find_nearest(&self, config: &[f64]) -> usize {
        self.nodes
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let dist_a = self.distance(&a.config, config);
                let dist_b = self.distance(&b.config, config);
                dist_a.partial_cmp(&dist_b).unwrap()
            })
            .map(|(idx, _)| idx)
            .unwrap()
    }

    /// 向目标配置扩展
    fn steer(&self, from: &[f64], to: &[f64]) -> Vec<f64> {
        let dist = self.distance(from, to);
        if dist <= self.config.step_size {
            return to.to_vec();
        }

        let ratio = self.config.step_size / dist;
        from.iter()
            .zip(to.iter())
            .map(|(f, t)| f + (t - f) * ratio)
            .collect()
    }

    /// 检查路径是否有效
    fn is_path_valid<F>(&self, from: &[f64], to: &[f64], is_valid: &F) -> bool
    where
        F: Fn(&[f64]) -> bool,
    {
        let dist = self.distance(from, to);
        let steps = (dist / (self.config.step_size * 0.5)).ceil() as usize;

        for i in 1..=steps {
            let ratio = i as f64 / steps as f64;
            let config: Vec<f64> = from
                .iter()
                .zip(to.iter())
                .map(|(f, t)| f + (t - f) * ratio)
                .collect();

            if !is_valid(&config) {
                return false;
            }
        }

        true
    }

    /// 计算配置空间距离
    fn distance(&self, a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    /// 提取路径
    fn extract_path(&self, goal_idx: usize) -> Vec<Vec<f64>> {
        let mut path = Vec::new();
        let mut current_idx = Some(goal_idx);

        while let Some(idx) = current_idx {
            let node = &self.nodes[idx];
            path.push(node.config.clone());
            current_idx = node.parent;
        }

        path.reverse();
        path
    }

    /// 生成伪随机数 [0, 1)
    fn random_f64(&self) -> f64 {
        // 简单的线性同余生成器
        static mut SEED: u64 = 12345;
        unsafe {
            SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
            ((SEED / 65536) % 32768) as f64 / 32768.0
        }
    }
}

/// RRT* 路径规划器（优化版本）
pub struct RRTStarPlanner {
    /// 基础 RRT 规划器
    rrt: RRTPlanner,
    /// 重连半径
    rewire_radius: f64,
}

impl RRTStarPlanner {
    /// 创建新的 RRT* 规划器
    pub fn new(dim: usize, lower_bounds: Vec<f64>, upper_bounds: Vec<f64>) -> Self {
        Self {
            rrt: RRTPlanner::new(dim, lower_bounds, upper_bounds),
            rewire_radius: 1.0,
        }
    }

    /// 设置配置
    pub fn with_config(mut self, config: PlannerConfig) -> Self {
        self.rrt = self.rrt.with_config(config);
        self
    }

    /// 设置重连半径
    pub fn with_rewire_radius(mut self, radius: f64) -> Self {
        self.rewire_radius = radius;
        self
    }

    /// 规划路径（RRT* 算法）
    pub fn plan<F>(&mut self, start: &[f64], goal: &[f64], is_valid: F) -> Option<Vec<Vec<f64>>>
    where
        F: Fn(&[f64]) -> bool,
    {
        assert_eq!(start.len(), self.rrt.dim);
        assert_eq!(goal.len(), self.rrt.dim);

        // 初始化树
        self.rrt.nodes.clear();
        self.rrt.nodes.push(RRTNode {
            config: start.to_vec(),
            parent: None,
            cost: 0.0,
        });

        let mut goal_idx = None;

        // RRT* 主循环
        for _ in 0..self.rrt.config.max_iterations {
            let random_config = if self.rrt.random_f64() < self.rrt.config.goal_sample_rate {
                goal.to_vec()
            } else {
                self.rrt.sample_random_config()
            };

            let nearest_idx = self.rrt.find_nearest(&random_config);
            let nearest = &self.rrt.nodes[nearest_idx];
            let new_config = self.rrt.steer(&nearest.config, &random_config);

            if !is_valid(&new_config)
                || !self
                    .rrt
                    .is_path_valid(&nearest.config, &new_config, &is_valid)
            {
                continue;
            }

            // 找到附近节点
            let near_indices = self.find_near_nodes(&new_config);

            // 选择最优父节点
            let mut best_parent = nearest_idx;
            let mut best_cost = nearest.cost + self.rrt.distance(&nearest.config, &new_config);

            for &near_idx in &near_indices {
                let near_node = &self.rrt.nodes[near_idx];
                let cost = near_node.cost + self.rrt.distance(&near_node.config, &new_config);

                if cost < best_cost
                    && self
                        .rrt
                        .is_path_valid(&near_node.config, &new_config, &is_valid)
                {
                    best_parent = near_idx;
                    best_cost = cost;
                }
            }

            // 添加新节点
            let new_idx = self.rrt.nodes.len();
            self.rrt.nodes.push(RRTNode {
                config: new_config.clone(),
                parent: Some(best_parent),
                cost: best_cost,
            });

            // 重连附近节点
            for &near_idx in &near_indices {
                let near_cost = self.rrt.nodes[near_idx].cost;
                let new_cost = best_cost
                    + self
                        .rrt
                        .distance(&new_config, &self.rrt.nodes[near_idx].config);

                if new_cost < near_cost
                    && self.rrt.is_path_valid(
                        &new_config,
                        &self.rrt.nodes[near_idx].config,
                        &is_valid,
                    )
                {
                    self.rrt.nodes[near_idx].parent = Some(new_idx);
                    self.rrt.nodes[near_idx].cost = new_cost;
                }
            }

            // 检查是否到达目标
            if self.rrt.distance(&new_config, goal) < self.rrt.config.goal_tolerance {
                goal_idx = Some(new_idx);
            }
        }

        goal_idx.map(|idx| self.rrt.extract_path(idx))
    }

    /// 找到附近节点
    fn find_near_nodes(&self, config: &[f64]) -> Vec<usize> {
        self.rrt
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| self.rrt.distance(&node.config, config) < self.rewire_radius)
            .map(|(idx, _)| idx)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rrt_2d() {
        let mut planner = RRTPlanner::new(2, vec![-5.0, -5.0], vec![5.0, 5.0]);
        planner = planner.with_config(PlannerConfig {
            max_iterations: 1000,
            step_size: 0.5,
            goal_tolerance: 0.2,
            goal_sample_rate: 0.1,
        });

        let start = vec![0.0, 0.0];
        let goal = vec![3.0, 3.0];

        let path = planner.plan(&start, &goal, |_| true);
        assert!(path.is_some());

        let path = path.unwrap();
        assert!(path.len() >= 2);
        assert_eq!(path[0], start);
    }

    #[test]
    fn test_rrt_with_obstacle() {
        let mut planner = RRTPlanner::new(2, vec![-5.0, -5.0], vec![5.0, 5.0]);

        let start = vec![0.0, 0.0];
        let goal = vec![3.0, 3.0];

        // 障碍物：圆心 (1.5, 1.5)，半径 0.5
        let is_valid = |config: &[f64]| {
            let dx = config[0] - 1.5;
            let dy = config[1] - 1.5;
            dx * dx + dy * dy > 0.25
        };

        let path = planner.plan(&start, &goal, is_valid);
        assert!(path.is_some());
    }

    #[test]
    fn test_rrt_star() {
        let mut planner =
            RRTStarPlanner::new(2, vec![-5.0, -5.0], vec![5.0, 5.0]).with_rewire_radius(1.0);

        let start = vec![0.0, 0.0];
        let goal = vec![3.0, 3.0];

        let path = planner.plan(&start, &goal, |_| true);
        assert!(path.is_some());
    }

    #[test]
    fn test_distance() {
        let planner = RRTPlanner::new(2, vec![-5.0, -5.0], vec![5.0, 5.0]);
        let a = vec![0.0, 0.0];
        let b = vec![3.0, 4.0];
        assert!((planner.distance(&a, &b) - 5.0).abs() < 1e-10);
    }
}
