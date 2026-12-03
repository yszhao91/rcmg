//! 过约束分析的稳定公开数据契约。

use alloc::vec::Vec;
use rcmg_linalg::DenseMatrix;

/// 秩分析方法。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RankAnalysisMethod {
    /// 带列主元 QR，适合交互式大型系统。
    #[default]
    QR,
    /// SVD，适合病态系统诊断。
    SVD,
}

/// 面向兼容 API 的动态 SVD 结果。
#[derive(Debug, Clone)]
pub struct SVDResult {
    /// 左奇异向量矩阵。
    pub u: DenseMatrix,
    /// 降序奇异值。
    pub singular_values: Vec<f32>,
    /// 右奇异向量转置矩阵。
    pub v_t: DenseMatrix,
}

impl SVDResult {
    /// 按绝对阈值返回数值秩。
    pub fn rank(&self, tolerance: f32) -> usize {
        self.singular_values
            .iter()
            .filter(|value| **value > tolerance)
            .count()
    }

    /// 返回最大与最小非零奇异值之比。
    pub fn condition_number(&self) -> f32 {
        let Some(maximum) = self.singular_values.first().copied() else {
            return 0.0;
        };
        let minimum = self
            .singular_values
            .iter()
            .rev()
            .find(|value| **value > 1.0e-12)
            .copied()
            .unwrap_or(0.0);
        if minimum > 0.0 {
            maximum / minimum
        } else {
            f32::INFINITY
        }
    }

    /// 返回阈值下的零奇异值索引。
    pub fn null_space_indices(&self, tolerance: f32) -> Vec<usize> {
        self.singular_values
            .iter()
            .enumerate()
            .filter(|(_, value)| **value <= tolerance)
            .map(|(index, _)| index)
            .collect()
    }
}

/// 一个约束系统的秩、冗余和自由度诊断。
#[derive(Debug, Clone)]
pub struct ConstraintSystemAnalysis {
    /// 有效约束秩。
    pub rank: usize,
    /// 约束记录总数。
    pub constraint_count: usize,
    /// 系统总自由度数。
    pub total_dof: usize,
    /// 是否存在冗余约束。
    pub is_overconstrained: bool,
    /// 是否仍存在未约束自由度。
    pub is_underconstrained: bool,
    /// 可移除而不降低秩的约束索引；简略报告省略，数量使用redundancy()。
    pub redundant_constraints: Vec<usize>,
    /// 构成当前行空间基的约束索引；简略报告省略，数量使用independent_count()。
    pub independent_constraints: Vec<usize>,
    /// 未被约束消除的自由度数。
    pub remaining_dof: usize,
    /// 实际采用的秩分析方法。
    pub method_used: RankAnalysisMethod,
    /// SVD 模式下的奇异值谱。
    pub singular_values: Option<Vec<f32>>,
    /// SVD 模式下的条件数。
    pub condition_number: Option<f32>,
    /// 约束记录数减去数值秩。
    pub overconstraint_degree: usize,
    /// 总自由度减去数值秩。
    pub underconstraint_degree: usize,
}

struct AnalysisParts {
    rank: usize,
    constraint_count: usize,
    total_dof: usize,
    redundant_constraints: Vec<usize>,
    independent_constraints: Vec<usize>,
    method_used: RankAnalysisMethod,
    singular_values: Option<Vec<f32>>,
    condition_number: Option<f32>,
}

impl ConstraintSystemAnalysis {
    /// 构造 QR 分析结果。
    pub fn new(
        rank: usize,
        constraint_count: usize,
        total_dof: usize,
        redundant_constraints: Vec<usize>,
        independent_constraints: Vec<usize>,
    ) -> Self {
        Self::from_parts(AnalysisParts {
            rank,
            constraint_count,
            total_dof,
            redundant_constraints,
            independent_constraints,
            method_used: RankAnalysisMethod::QR,
            singular_values: None,
            condition_number: None,
        })
    }

    /// 构造带奇异值谱的 SVD 分析结果。
    pub fn with_svd(
        rank: usize,
        constraint_count: usize,
        total_dof: usize,
        redundant_constraints: Vec<usize>,
        independent_constraints: Vec<usize>,
        singular_values: Vec<f32>,
        condition_number: f32,
    ) -> Self {
        Self::from_parts(AnalysisParts {
            rank,
            constraint_count,
            total_dof,
            redundant_constraints,
            independent_constraints,
            method_used: RankAnalysisMethod::SVD,
            singular_values: Some(singular_values),
            condition_number: Some(condition_number),
        })
    }

    fn from_parts(parts: AnalysisParts) -> Self {
        let AnalysisParts {
            rank,
            constraint_count,
            total_dof,
            redundant_constraints,
            independent_constraints,
            method_used,
            singular_values,
            condition_number,
        } = parts;
        let remaining_dof = total_dof.saturating_sub(rank);
        let overconstraint_degree = constraint_count.saturating_sub(rank);
        Self {
            rank,
            constraint_count,
            total_dof,
            // 是否展示详细索引不能改变同一系统的秩诊断结论。
            is_overconstrained: overconstraint_degree > 0,
            is_underconstrained: remaining_dof > 0,
            redundant_constraints,
            independent_constraints,
            remaining_dof,
            method_used,
            singular_values,
            condition_number,
            overconstraint_degree,
            underconstraint_degree: remaining_dof,
        }
    }

    /// 返回冗余约束数量，不受详细索引清单是否省略影响。
    pub fn redundancy(&self) -> usize {
        self.overconstraint_degree
    }
    /// 返回独立约束数量，不受详细索引清单是否省略影响。
    pub fn independent_count(&self) -> usize {
        self.rank
    }
    /// 判断 SVD 条件数是否低于给定阈值。
    pub fn is_well_conditioned(&self, threshold: f32) -> bool {
        self.condition_number
            .is_none_or(|condition| condition < threshold)
    }
    /// 返回最小奇异值。
    pub fn smallest_singular_value(&self) -> Option<f32> {
        self.singular_values
            .as_ref()
            .and_then(|values| values.last().copied())
    }
    /// 返回最大奇异值。
    pub fn largest_singular_value(&self) -> Option<f32> {
        self.singular_values
            .as_ref()
            .and_then(|values| values.first().copied())
    }
}
