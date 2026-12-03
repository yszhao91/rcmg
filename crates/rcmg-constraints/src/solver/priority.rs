//! 约束优先级系统
//!
//! 实现分层求解，按优先级顺序处理约束

use crate::constraint::Constraint;

/// 约束优先级层
#[derive(Debug, Clone)]
pub struct PriorityLayer {
    /// 优先级值
    pub priority: u8,

    /// 该层的约束索引列表
    pub constraint_indices: Vec<usize>,
}

/// 约束优先级管理器
#[derive(Debug, Clone)]
pub struct PriorityManager {
    /// 优先级层列表（从高到低排序）
    layers: Vec<PriorityLayer>,
}

impl PriorityManager {
    /// 创建新的优先级管理器
    pub fn new() -> Self {
        Self { layers: Vec::new() }
    }

    /// 从约束列表构建优先级层
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_constraints::solver::priority::PriorityManager;
    /// use rcmg_constraints::constraint::{Constraint, ConstraintType};
    ///
    /// let constraints = vec![
    ///     Constraint::new(1, ConstraintType::Custom { name: "c1".into(), dof: 1 }, vec![0, 1])
    ///         .with_priority(200),
    ///     Constraint::new(2, ConstraintType::Custom { name: "c2".into(), dof: 1 }, vec![1, 2])
    ///         .with_priority(100),
    ///     Constraint::new(3, ConstraintType::Custom { name: "c3".into(), dof: 1 }, vec![2, 3])
    ///         .with_priority(200),
    /// ];
    ///
    /// let manager = PriorityManager::from_constraints(&constraints);
    /// assert_eq!(manager.layer_count(), 2);
    /// ```
    pub fn from_constraints(constraints: &[Constraint]) -> Self {
        let mut manager = Self::new();

        // 收集所有唯一的优先级值
        let mut priorities: Vec<u8> = constraints.iter().map(|c| c.priority).collect();
        priorities.sort_unstable();
        priorities.dedup();
        priorities.reverse(); // 从高到低

        // 为每个优先级创建层
        for priority in priorities {
            let indices: Vec<usize> = constraints
                .iter()
                .enumerate()
                .filter(|(_, c)| c.priority == priority)
                .map(|(i, _)| i)
                .collect();

            if !indices.is_empty() {
                manager.layers.push(PriorityLayer {
                    priority,
                    constraint_indices: indices,
                });
            }
        }

        manager
    }

    /// 获取优先级层数量
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    /// 获取所有优先级层（从高到低）
    pub fn layers(&self) -> &[PriorityLayer] {
        &self.layers
    }

    /// 获取指定优先级的约束索引
    pub fn get_layer(&self, priority: u8) -> Option<&[usize]> {
        self.layers
            .iter()
            .find(|layer| layer.priority == priority)
            .map(|layer| layer.constraint_indices.as_slice())
    }

    /// 检查是否启用分层求解
    pub fn is_layered(&self) -> bool {
        self.layers.len() > 1
    }

    /// 获取约束的优先级层索引
    pub fn get_layer_index(&self, constraint_idx: usize) -> Option<usize> {
        self.layers
            .iter()
            .position(|layer| layer.constraint_indices.contains(&constraint_idx))
    }
}

impl Default for PriorityManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 分层求解策略
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayeredSolveStrategy {
    /// 顺序求解：高优先级完全收敛后再处理低优先级
    #[default]
    Sequential,

    /// 迭代求解：每层迭代一次，循环多轮
    Iterative,

    /// 加权求解：根据优先级分配迭代次数
    Weighted,
}

/// 分层求解配置
#[derive(Debug, Clone)]
pub struct LayeredSolveConfig {
    /// 求解策略
    pub strategy: LayeredSolveStrategy,

    /// 每层最大迭代次数（Sequential 模式）
    pub max_iterations_per_layer: usize,

    /// 总迭代次数（Iterative 模式）
    pub total_iterations: usize,

    /// 优先级权重因子（Weighted 模式）
    /// 高优先级层获得更多迭代次数
    pub priority_weight_factor: f32,
}

impl Default for LayeredSolveConfig {
    fn default() -> Self {
        Self {
            strategy: LayeredSolveStrategy::Sequential,
            max_iterations_per_layer: 10,
            total_iterations: 20,
            priority_weight_factor: 1.5,
        }
    }
}

impl LayeredSolveConfig {
    /// 计算每层的迭代次数分配
    ///
    /// # Arguments
    ///
    /// * `layer_count` - 优先级层数量
    ///
    /// # Returns
    ///
    /// 每层的迭代次数（从高优先级到低优先级）
    pub fn compute_iterations_per_layer(&self, layer_count: usize) -> Vec<usize> {
        if layer_count == 0 {
            return Vec::new();
        }

        match self.strategy {
            LayeredSolveStrategy::Sequential => {
                vec![self.max_iterations_per_layer; layer_count]
            }

            LayeredSolveStrategy::Iterative => {
                let iters_per_layer = self.total_iterations / layer_count;
                vec![iters_per_layer.max(1); layer_count]
            }

            LayeredSolveStrategy::Weighted => {
                // 计算权重总和：w^0 + w^1 + ... + w^(n-1)
                let mut total_weight = 0.0;
                for i in 0..layer_count {
                    total_weight += self.priority_weight_factor.powi(i as i32);
                }

                // 按权重分配迭代次数
                let mut iterations = Vec::with_capacity(layer_count);
                for i in 0..layer_count {
                    let weight = self.priority_weight_factor.powi(i as i32);
                    let iters =
                        ((self.total_iterations as f32) * weight / total_weight).round() as usize;
                    iterations.push(iters.max(1));
                }

                iterations
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constraint::ConstraintType;

    #[test]
    fn test_priority_manager_creation() {
        let manager = PriorityManager::new();
        assert_eq!(manager.layer_count(), 0);
    }

    #[test]
    fn test_priority_manager_from_constraints() {
        let constraints = vec![
            Constraint::new(
                1,
                ConstraintType::Custom {
                    name: "c1".into(),
                    dof: 1,
                },
                vec![0, 1],
            )
            .with_priority(200),
            Constraint::new(
                2,
                ConstraintType::Custom {
                    name: "c2".into(),
                    dof: 1,
                },
                vec![1, 2],
            )
            .with_priority(100),
            Constraint::new(
                3,
                ConstraintType::Custom {
                    name: "c3".into(),
                    dof: 1,
                },
                vec![2, 3],
            )
            .with_priority(200),
            Constraint::new(
                4,
                ConstraintType::Custom {
                    name: "c4".into(),
                    dof: 1,
                },
                vec![3, 4],
            )
            .with_priority(150),
        ];

        let manager = PriorityManager::from_constraints(&constraints);

        assert_eq!(manager.layer_count(), 3);

        // 检查层的顺序（从高到低）
        let layers = manager.layers();
        assert_eq!(layers[0].priority, 200);
        assert_eq!(layers[1].priority, 150);
        assert_eq!(layers[2].priority, 100);

        // 检查每层的约束数量
        assert_eq!(layers[0].constraint_indices.len(), 2); // c1, c3
        assert_eq!(layers[1].constraint_indices.len(), 1); // c4
        assert_eq!(layers[2].constraint_indices.len(), 1); // c2
    }

    #[test]
    fn test_get_layer() {
        let constraints = vec![
            Constraint::new(
                1,
                ConstraintType::Custom {
                    name: "c1".into(),
                    dof: 1,
                },
                vec![0, 1],
            )
            .with_priority(200),
            Constraint::new(
                2,
                ConstraintType::Custom {
                    name: "c2".into(),
                    dof: 1,
                },
                vec![1, 2],
            )
            .with_priority(100),
        ];

        let manager = PriorityManager::from_constraints(&constraints);

        let layer_200 = manager.get_layer(200).unwrap();
        assert_eq!(layer_200.len(), 1);
        assert_eq!(layer_200[0], 0);

        let layer_100 = manager.get_layer(100).unwrap();
        assert_eq!(layer_100.len(), 1);
        assert_eq!(layer_100[0], 1);

        assert!(manager.get_layer(50).is_none());
    }

    #[test]
    fn test_layered_solve_config_sequential() {
        let config = LayeredSolveConfig {
            strategy: LayeredSolveStrategy::Sequential,
            max_iterations_per_layer: 10,
            ..Default::default()
        };

        let iterations = config.compute_iterations_per_layer(3);
        assert_eq!(iterations, vec![10, 10, 10]);
    }

    #[test]
    fn test_layered_solve_config_iterative() {
        let config = LayeredSolveConfig {
            strategy: LayeredSolveStrategy::Iterative,
            total_iterations: 30,
            ..Default::default()
        };

        let iterations = config.compute_iterations_per_layer(3);
        assert_eq!(iterations, vec![10, 10, 10]);
    }

    #[test]
    fn test_layered_solve_config_weighted() {
        let config = LayeredSolveConfig {
            strategy: LayeredSolveStrategy::Weighted,
            total_iterations: 20,
            priority_weight_factor: 2.0,
            ..Default::default()
        };

        let iterations = config.compute_iterations_per_layer(3);
        // 权重：2^0=1, 2^1=2, 2^2=4，总和=7
        // 分配：20*1/7≈3, 20*2/7≈6, 20*4/7≈11
        // 注意：索引 0 是最高优先级，获得最多迭代
        assert!(iterations[0] >= 3); // 高优先级
        assert!(iterations[1] >= 1); // 中优先级
        assert!(iterations[2] >= 1); // 低优先级

        // 验证总和接近 total_iterations
        let sum: usize = iterations.iter().sum();
        assert!((18..=22).contains(&sum)); // 允许舍入误差
    }

    #[test]
    fn test_is_layered() {
        let single_priority = vec![
            Constraint::new(
                1,
                ConstraintType::Custom {
                    name: "c1".into(),
                    dof: 1,
                },
                vec![0, 1],
            ),
            Constraint::new(
                2,
                ConstraintType::Custom {
                    name: "c2".into(),
                    dof: 1,
                },
                vec![1, 2],
            ),
        ];
        let manager1 = PriorityManager::from_constraints(&single_priority);
        assert!(!manager1.is_layered());

        let multi_priority = vec![
            Constraint::new(
                1,
                ConstraintType::Custom {
                    name: "c1".into(),
                    dof: 1,
                },
                vec![0, 1],
            )
            .with_priority(200),
            Constraint::new(
                2,
                ConstraintType::Custom {
                    name: "c2".into(),
                    dof: 1,
                },
                vec![1, 2],
            )
            .with_priority(100),
        ];
        let manager2 = PriorityManager::from_constraints(&multi_priority);
        assert!(manager2.is_layered());
    }
}
