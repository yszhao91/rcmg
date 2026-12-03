//! 预算受控的精确最小基数约束冲突搜索。

use super::conflict_isolation::{
    isolate_subset_minimal_conflict, ConflictIsolationError, ConflictIsolationOptions,
    ConflictIsolationStatus, ConstraintSubsetFeasibility,
};

/// 最小基数冲突搜索状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimumConflictIsolationStatus {
    /// 全候选集合可行。
    Feasible,
    /// 已证明返回冲突具有最小基数。
    Isolated,
    /// 找到冲突，但不可判定子集阻止最小基数证明。
    PartiallyIsolated,
    /// 空候选集仍不可行。
    IntrinsicInfeasibility,
    /// 全集可行性不可判定。
    Indeterminate,
    /// 搜索预算耗尽，返回当前最优上界。
    EvaluationBudgetExhausted,
}

/// 最小基数冲突搜索的可审计报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinimumConflictIsolationReport {
    /// 搜索终止状态。
    pub status: MinimumConflictIsolationStatus,
    /// 当前最小已知不可行子集。
    pub conflict_indices: Vec<usize>,
    /// 实际调用可行性 oracle 的总次数。
    pub evaluations: usize,
    /// 初始删除阶段是否证明当前上界为子集最小。
    pub subset_minimality_proven: bool,
    /// 是否排除了所有更小基数的不可行子集。
    pub cardinality_proven: bool,
    /// 搜索中不可判定的子集数量。
    pub indeterminate_evaluations: usize,
}

/// 搜索最小基数不可行约束子集。
///
/// 算法先调用确定性 MUS 隔离获得上界，再按基数递增检查全部更小组合。最坏复杂度为
/// 指数级，因此所有调用都受 `maximum_evaluations` 硬预算限制。
pub fn isolate_minimum_cardinality_conflict<F>(
    constraint_count: usize,
    options: ConflictIsolationOptions,
    mut evaluate: F,
) -> Result<MinimumConflictIsolationReport, ConflictIsolationError>
where
    F: FnMut(&[usize]) -> ConstraintSubsetFeasibility,
{
    let subset = isolate_subset_minimal_conflict(constraint_count, options, &mut evaluate)?;
    let mut evaluations = subset.evaluations;
    let mut indeterminate_evaluations = subset.indeterminate_indices.len();
    match subset.status {
        ConflictIsolationStatus::Feasible => {
            return Ok(report(
                MinimumConflictIsolationStatus::Feasible,
                Vec::new(),
                evaluations,
                true,
                true,
                0,
            ))
        }
        ConflictIsolationStatus::IntrinsicInfeasibility => {
            return Ok(report(
                MinimumConflictIsolationStatus::IntrinsicInfeasibility,
                Vec::new(),
                evaluations,
                true,
                true,
                0,
            ))
        }
        ConflictIsolationStatus::Indeterminate => {
            return Ok(report(
                MinimumConflictIsolationStatus::Indeterminate,
                subset.conflict_indices,
                evaluations,
                false,
                false,
                1,
            ))
        }
        ConflictIsolationStatus::EvaluationBudgetExhausted => {
            return Ok(report(
                MinimumConflictIsolationStatus::EvaluationBudgetExhausted,
                subset.conflict_indices,
                evaluations,
                false,
                false,
                indeterminate_evaluations,
            ))
        }
        ConflictIsolationStatus::Isolated | ConflictIsolationStatus::PartiallyIsolated => {}
    }
    let best = subset.conflict_indices;
    if best.len() <= 1 {
        return Ok(report(
            MinimumConflictIsolationStatus::Isolated,
            best,
            evaluations,
            subset.minimality_proven,
            true,
            indeterminate_evaluations,
        ));
    }
    let mut indeterminate_below = false;
    for cardinality in 1..best.len() {
        let mut combination = (0..cardinality).collect::<Vec<_>>();
        let mut indeterminate_at_cardinality = false;
        loop {
            if evaluations >= options.maximum_evaluations {
                return Ok(report(
                    MinimumConflictIsolationStatus::EvaluationBudgetExhausted,
                    best,
                    evaluations,
                    subset.minimality_proven,
                    false,
                    indeterminate_evaluations,
                ));
            }
            evaluations += 1;
            match evaluate(&combination) {
                ConstraintSubsetFeasibility::Infeasible => {
                    return Ok(report(
                        if indeterminate_below {
                            MinimumConflictIsolationStatus::PartiallyIsolated
                        } else {
                            MinimumConflictIsolationStatus::Isolated
                        },
                        combination,
                        evaluations,
                        !indeterminate_below,
                        !indeterminate_below,
                        indeterminate_evaluations,
                    ))
                }
                ConstraintSubsetFeasibility::Indeterminate => {
                    indeterminate_evaluations += 1;
                    indeterminate_at_cardinality = true;
                }
                ConstraintSubsetFeasibility::Feasible => {}
            }
            if !advance_combination(&mut combination, constraint_count) {
                break;
            }
        }
        indeterminate_below |= indeterminate_at_cardinality;
    }
    Ok(report(
        if indeterminate_below {
            MinimumConflictIsolationStatus::PartiallyIsolated
        } else {
            MinimumConflictIsolationStatus::Isolated
        },
        best,
        evaluations,
        subset.minimality_proven,
        !indeterminate_below,
        indeterminate_evaluations,
    ))
}

fn advance_combination(values: &mut [usize], universe: usize) -> bool {
    for cursor in (0..values.len()).rev() {
        let maximum = universe - (values.len() - cursor);
        if values[cursor] < maximum {
            values[cursor] += 1;
            for next in cursor + 1..values.len() {
                values[next] = values[next - 1] + 1;
            }
            return true;
        }
    }
    false
}

fn report(
    status: MinimumConflictIsolationStatus,
    conflict_indices: Vec<usize>,
    evaluations: usize,
    subset_minimality_proven: bool,
    cardinality_proven: bool,
    indeterminate_evaluations: usize,
) -> MinimumConflictIsolationReport {
    MinimumConflictIsolationReport {
        status,
        conflict_indices,
        evaluations,
        subset_minimality_proven,
        cardinality_proven,
        indeterminate_evaluations,
    }
}
