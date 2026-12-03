//! 基于真实可行性判定的通用约束子集最小冲突隔离。

/// 一个约束子集的可行性结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintSubsetFeasibility {
    /// 子集在调用方定义的求解精度下可行。
    Feasible,
    /// 子集不可行。
    Infeasible,
    /// 求解失败、超时或数值证据不足，不能判断。
    Indeterminate,
}

/// 冲突隔离终止状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictIsolationStatus {
    /// 全部候选约束可行，不存在冲突。
    Feasible,
    /// 已证明得到一个子集最小冲突集。
    Isolated,
    /// 部分删除试验不可判定，返回候选冲突但未证明最小性。
    PartiallyIsolated,
    /// 空约束集仍不可行，冲突来自候选集之外的固定模型。
    IntrinsicInfeasibility,
    /// 首次可行性判定不可确定。
    Indeterminate,
    /// 可行性调用预算耗尽。
    EvaluationBudgetExhausted,
}

/// 子集最小冲突隔离资源策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConflictIsolationOptions {
    /// 允许分析的最大候选约束数量。
    pub maximum_constraints: usize,
    /// 允许调用可行性 oracle 的最大次数。
    pub maximum_evaluations: usize,
}

impl Default for ConflictIsolationOptions {
    fn default() -> Self {
        Self {
            maximum_constraints: 512,
            maximum_evaluations: 1024,
        }
    }
}

/// 冲突隔离输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictIsolationError {
    /// 数量或预算为零。
    InvalidOptions,
    /// 候选数量超过显式资源上限。
    ConstraintLimitExceeded { count: usize, limit: usize },
}

/// 可审计的约束冲突隔离报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictIsolationReport {
    /// 终止状态。
    pub status: ConflictIsolationStatus,
    /// 原候选索引中的冲突成员；部分状态下是尚未排除的候选。
    pub conflict_indices: Vec<usize>,
    /// 已证明可以移除而仍保持不可行的候选索引。
    pub removed_indices: Vec<usize>,
    /// 删除试验不可判定、因此被保守保留的候选索引。
    pub indeterminate_indices: Vec<usize>,
    /// 实际调用 oracle 的次数。
    pub evaluations: usize,
    /// 是否逐项证明了结果的子集最小性。
    pub minimality_proven: bool,
}

/// 使用确定性删除算法隔离一个子集最小冲突集。
///
/// `evaluate` 接收升序原始索引。调用方必须保证可行性在增加约束时单调，且对相同输入
/// 返回一致结果。该算法证明的是 subset-minimal，不承诺最小基数。
pub fn isolate_subset_minimal_conflict<F>(
    constraint_count: usize,
    options: ConflictIsolationOptions,
    mut evaluate: F,
) -> Result<ConflictIsolationReport, ConflictIsolationError>
where
    F: FnMut(&[usize]) -> ConstraintSubsetFeasibility,
{
    validate(constraint_count, options)?;
    let mut evaluations = 1;
    match evaluate(&[]) {
        ConstraintSubsetFeasibility::Infeasible => {
            return Ok(report(
                ConflictIsolationStatus::IntrinsicInfeasibility,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                evaluations,
                true,
            ))
        }
        ConstraintSubsetFeasibility::Indeterminate => {
            return Ok(report(
                ConflictIsolationStatus::Indeterminate,
                (0..constraint_count).collect(),
                Vec::new(),
                Vec::new(),
                evaluations,
                false,
            ))
        }
        ConstraintSubsetFeasibility::Feasible => {}
    }
    if constraint_count == 0 {
        return Ok(report(
            ConflictIsolationStatus::Feasible,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            evaluations,
            true,
        ));
    }
    if evaluations >= options.maximum_evaluations {
        return Ok(report(
            ConflictIsolationStatus::EvaluationBudgetExhausted,
            (0..constraint_count).collect(),
            Vec::new(),
            Vec::new(),
            evaluations,
            false,
        ));
    }
    let mut active = (0..constraint_count).collect::<Vec<_>>();
    evaluations += 1;
    match evaluate(&active) {
        ConstraintSubsetFeasibility::Feasible => {
            return Ok(report(
                ConflictIsolationStatus::Feasible,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                evaluations,
                true,
            ))
        }
        ConstraintSubsetFeasibility::Indeterminate => {
            return Ok(report(
                ConflictIsolationStatus::Indeterminate,
                active,
                Vec::new(),
                Vec::new(),
                evaluations,
                false,
            ))
        }
        ConstraintSubsetFeasibility::Infeasible => {}
    }
    let mut removed = Vec::new();
    let mut indeterminate = Vec::new();
    let mut cursor = 0;
    while cursor < active.len() {
        if evaluations >= options.maximum_evaluations {
            return Ok(report(
                ConflictIsolationStatus::EvaluationBudgetExhausted,
                active,
                removed,
                indeterminate,
                evaluations,
                false,
            ));
        }
        let candidate = active[cursor];
        let mut trial = active.clone();
        trial.remove(cursor);
        evaluations += 1;
        match evaluate(&trial) {
            ConstraintSubsetFeasibility::Infeasible => {
                active = trial;
                removed.push(candidate);
            }
            ConstraintSubsetFeasibility::Feasible => cursor += 1,
            ConstraintSubsetFeasibility::Indeterminate => {
                indeterminate.push(candidate);
                cursor += 1;
            }
        }
    }
    removed.sort_unstable();
    let proven = indeterminate.is_empty();
    Ok(report(
        if proven {
            ConflictIsolationStatus::Isolated
        } else {
            ConflictIsolationStatus::PartiallyIsolated
        },
        active,
        removed,
        indeterminate,
        evaluations,
        proven,
    ))
}

fn validate(count: usize, options: ConflictIsolationOptions) -> Result<(), ConflictIsolationError> {
    if options.maximum_constraints == 0 || options.maximum_evaluations == 0 {
        return Err(ConflictIsolationError::InvalidOptions);
    }
    if count > options.maximum_constraints {
        return Err(ConflictIsolationError::ConstraintLimitExceeded {
            count,
            limit: options.maximum_constraints,
        });
    }
    Ok(())
}

fn report(
    status: ConflictIsolationStatus,
    conflict_indices: Vec<usize>,
    removed_indices: Vec<usize>,
    indeterminate_indices: Vec<usize>,
    evaluations: usize,
    minimality_proven: bool,
) -> ConflictIsolationReport {
    ConflictIsolationReport {
        status,
        conflict_indices,
        removed_indices,
        indeterminate_indices,
        evaluations,
        minimality_proven,
    }
}
