//! 多冲突集合的预算受控最小代价约束移除规划。

/// 冲突修复规划资源策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConflictRepairOptions {
    /// 最大约束数量。
    pub maximum_constraints: usize,
    /// 最大冲突集合数量。
    pub maximum_conflicts: usize,
    /// 分支限界最大访问节点数。
    pub maximum_search_nodes: usize,
}

impl Default for ConflictRepairOptions {
    fn default() -> Self {
        Self {
            maximum_constraints: 512,
            maximum_conflicts: 4096,
            maximum_search_nodes: 100_000,
        }
    }
}

/// 冲突修复规划状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictRepairStatus {
    /// 没有冲突，无需移除约束。
    NoConflict,
    /// 已证明得到全局最小代价命中集。
    Optimal,
    /// 搜索预算耗尽，返回当前最优可行方案。
    SearchBudgetExhausted,
    /// 存在空冲突集，候选约束移除无法修复固定模型。
    IntrinsicConflict,
}

/// 冲突修复输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictRepairError {
    InvalidOptions,
    InvalidRemovalCost(usize),
    InvalidConstraintIndex(usize),
    ConstraintLimitExceeded { count: usize, limit: usize },
    ConflictLimitExceeded { count: usize, limit: usize },
}

/// 最小代价约束移除计划。
#[derive(Debug, Clone, PartialEq)]
pub struct ConflictRepairReport {
    /// 规划状态。
    pub status: ConflictRepairStatus,
    /// 建议移除的原始约束索引。
    pub removal_indices: Vec<usize>,
    /// 建议方案总移除代价。
    pub total_cost: f64,
    /// 规范化后实际参与搜索的冲突数量。
    pub normalized_conflict_count: usize,
    /// 分支限界访问节点数。
    pub explored_nodes: usize,
    /// 是否证明了全局最优性。
    pub optimality_proven: bool,
}

/// 为多个冲突集合规划全局最小代价约束移除集合。
pub fn plan_minimum_cost_conflict_repair(
    constraint_count: usize,
    removal_costs: &[f64],
    conflict_sets: &[Vec<usize>],
    options: ConflictRepairOptions,
) -> Result<ConflictRepairReport, ConflictRepairError> {
    validate(constraint_count, removal_costs, conflict_sets, options)?;
    let conflicts = normalize(conflict_sets);
    if conflicts.iter().any(Vec::is_empty) {
        return Ok(report(
            ConflictRepairStatus::IntrinsicConflict,
            Vec::new(),
            f64::INFINITY,
            conflicts.len(),
            0,
            true,
        ));
    }
    if conflicts.is_empty() {
        return Ok(report(
            ConflictRepairStatus::NoConflict,
            Vec::new(),
            0.0,
            0,
            0,
            true,
        ));
    }
    let greedy = greedy_plan(constraint_count, removal_costs, &conflicts);
    let mut search = Search {
        costs: removal_costs,
        conflicts: &conflicts,
        selected: vec![false; constraint_count],
        best_cost: cost(&greedy, removal_costs),
        best: greedy,
        explored_nodes: 0,
        maximum_nodes: options.maximum_search_nodes,
        exhausted: false,
    };
    search.visit(0.0);
    search.best.sort_unstable();
    Ok(report(
        if search.exhausted {
            ConflictRepairStatus::SearchBudgetExhausted
        } else {
            ConflictRepairStatus::Optimal
        },
        search.best,
        search.best_cost,
        conflicts.len(),
        search.explored_nodes,
        !search.exhausted,
    ))
}

struct Search<'a> {
    costs: &'a [f64],
    conflicts: &'a [Vec<usize>],
    selected: Vec<bool>,
    best_cost: f64,
    best: Vec<usize>,
    explored_nodes: usize,
    maximum_nodes: usize,
    exhausted: bool,
}

impl Search<'_> {
    fn visit(&mut self, current_cost: f64) {
        if self.explored_nodes >= self.maximum_nodes {
            self.exhausted = true;
            return;
        }
        self.explored_nodes += 1;
        if current_cost >= self.best_cost {
            return;
        }
        let Some(conflict_index) = smallest_uncovered(self.conflicts, &self.selected) else {
            self.best_cost = current_cost;
            self.best = self
                .selected
                .iter()
                .enumerate()
                .filter_map(|(index, selected)| selected.then_some(index))
                .collect();
            return;
        };
        let lower_bound = disjoint_lower_bound(self.conflicts, self.costs, &self.selected);
        if current_cost + lower_bound >= self.best_cost {
            return;
        }
        let mut branches = self.conflicts[conflict_index].clone();
        branches.sort_by(|first, second| {
            self.costs[*first]
                .total_cmp(&self.costs[*second])
                .then_with(|| first.cmp(second))
        });
        for index in branches {
            if self.exhausted {
                break;
            }
            self.selected[index] = true;
            self.visit(current_cost + self.costs[index]);
            self.selected[index] = false;
        }
    }
}

fn normalize(values: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut conflicts = values
        .iter()
        .cloned()
        .map(|mut value| {
            value.sort_unstable();
            value.dedup();
            value
        })
        .collect::<Vec<_>>();
    conflicts.sort_by(|first, second| {
        first
            .len()
            .cmp(&second.len())
            .then_with(|| first.cmp(second))
    });
    conflicts.dedup();
    let mut minimal = Vec::<Vec<usize>>::new();
    for conflict in conflicts {
        if !minimal.iter().any(|value| is_subset(value, &conflict)) {
            minimal.push(conflict);
        }
    }
    minimal
}

fn greedy_plan(count: usize, costs: &[f64], conflicts: &[Vec<usize>]) -> Vec<usize> {
    let mut selected = vec![false; count];
    while smallest_uncovered(conflicts, &selected).is_some() {
        let best = (0..count)
            .filter(|index| !selected[*index])
            .filter_map(|index| {
                let coverage = conflicts
                    .iter()
                    .filter(|conflict| {
                        !conflict.iter().any(|item| selected[*item])
                            && conflict.binary_search(&index).is_ok()
                    })
                    .count();
                (coverage > 0).then_some((index, costs[index] / coverage as f64))
            })
            .min_by(|first, second| {
                first
                    .1
                    .total_cmp(&second.1)
                    .then_with(|| first.0.cmp(&second.0))
            })
            .map(|value| value.0)
            .expect("未覆盖冲突必须包含至少一个候选约束");
        selected[best] = true;
    }
    selected
        .iter()
        .enumerate()
        .filter_map(|(index, value)| value.then_some(index))
        .collect()
}

fn smallest_uncovered(conflicts: &[Vec<usize>], selected: &[bool]) -> Option<usize> {
    conflicts
        .iter()
        .enumerate()
        .filter(|(_, conflict)| !conflict.iter().any(|index| selected[*index]))
        .min_by(|first, second| {
            first
                .1
                .len()
                .cmp(&second.1.len())
                .then_with(|| first.1.cmp(second.1))
        })
        .map(|value| value.0)
}

fn disjoint_lower_bound(conflicts: &[Vec<usize>], costs: &[f64], selected: &[bool]) -> f64 {
    let mut used = vec![false; selected.len()];
    let mut bound = 0.0;
    for conflict in conflicts
        .iter()
        .filter(|conflict| !conflict.iter().any(|index| selected[*index]))
    {
        if conflict.iter().all(|index| !used[*index]) {
            bound += conflict
                .iter()
                .map(|index| costs[*index])
                .min_by(f64::total_cmp)
                .unwrap_or(0.0);
            for index in conflict {
                used[*index] = true;
            }
        }
    }
    bound
}

fn is_subset(first: &[usize], second: &[usize]) -> bool {
    first
        .iter()
        .all(|value| second.binary_search(value).is_ok())
}

fn cost(indices: &[usize], costs: &[f64]) -> f64 {
    indices.iter().map(|index| costs[*index]).sum()
}

fn validate(
    count: usize,
    costs: &[f64],
    conflicts: &[Vec<usize>],
    options: ConflictRepairOptions,
) -> Result<(), ConflictRepairError> {
    if options.maximum_constraints == 0
        || options.maximum_conflicts == 0
        || options.maximum_search_nodes == 0
        || costs.len() != count
    {
        return Err(ConflictRepairError::InvalidOptions);
    }
    if count > options.maximum_constraints {
        return Err(ConflictRepairError::ConstraintLimitExceeded {
            count,
            limit: options.maximum_constraints,
        });
    }
    if conflicts.len() > options.maximum_conflicts {
        return Err(ConflictRepairError::ConflictLimitExceeded {
            count: conflicts.len(),
            limit: options.maximum_conflicts,
        });
    }
    if let Some((index, _)) = costs
        .iter()
        .enumerate()
        .find(|(_, value)| !value.is_finite() || **value < 0.0)
    {
        return Err(ConflictRepairError::InvalidRemovalCost(index));
    }
    if let Some(index) = conflicts.iter().flatten().find(|index| **index >= count) {
        return Err(ConflictRepairError::InvalidConstraintIndex(*index));
    }
    Ok(())
}

fn report(
    status: ConflictRepairStatus,
    removal_indices: Vec<usize>,
    total_cost: f64,
    normalized_conflict_count: usize,
    explored_nodes: usize,
    optimality_proven: bool,
) -> ConflictRepairReport {
    ConflictRepairReport {
        status,
        removal_indices,
        total_cost,
        normalized_conflict_count,
        explored_nodes,
        optimality_proven,
    }
}
