//! 通用多方程约束组的 Jacobian 秩贡献分析。

use alloc::vec::Vec;

/// 一个约束在完整 Jacobian 中占用的连续行范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintRowGroup {
    pub first_row: usize,
    pub row_count: usize,
}

/// 分组秩分析数值选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupedRankAnalysisOptions {
    pub relative_tolerance: f64,
}

impl Default for GroupedRankAnalysisOptions {
    fn default() -> Self {
        Self {
            relative_tolerance: 1.0e-8,
        }
    }
}

/// 单个约束组对确定性独立基的秩贡献。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintGroupRankContribution {
    pub group_index: usize,
    pub equation_count: usize,
    pub rank_before: usize,
    pub rank_after: usize,
    pub independent_equations: usize,
    pub redundant_equations: usize,
}

/// 多方程约束组的完整秩报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupedConstraintRankAnalysis {
    pub rank: usize,
    pub equation_count: usize,
    pub total_dof: usize,
    pub remaining_dof: usize,
    pub redundant_equations: usize,
    pub independent_group_indices: Vec<usize>,
    pub redundant_group_indices: Vec<usize>,
    pub partially_redundant_group_indices: Vec<usize>,
    pub contributions: Vec<ConstraintGroupRankContribution>,
}

/// 分组 Jacobian 输入或分解错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupedRankAnalysisError {
    InvalidTolerance,
    InvalidJacobian,
    NonFiniteJacobian,
    InvalidRowGroups,
    RankDecompositionFailed,
}

/// 按输入组顺序构造确定性独立基并计算每组秩贡献。
pub fn analyze_grouped_constraint_rank(
    jacobian: &[Vec<f64>],
    groups: &[ConstraintRowGroup],
    total_dof: usize,
    options: GroupedRankAnalysisOptions,
) -> Result<GroupedConstraintRankAnalysis, GroupedRankAnalysisError> {
    validate(jacobian, groups, options)?;
    if groups.is_empty() {
        return Ok(GroupedConstraintRankAnalysis {
            rank: 0,
            equation_count: 0,
            total_dof,
            remaining_dof: total_dof,
            redundant_equations: 0,
            independent_group_indices: Vec::new(),
            redundant_group_indices: Vec::new(),
            partially_redundant_group_indices: Vec::new(),
            contributions: Vec::new(),
        });
    }
    let columns = jacobian.first().map_or(0, Vec::len);
    let threshold = options.relative_tolerance * jacobian.len().max(columns) as f64;
    let mut basis = Vec::<Vec<f64>>::new();
    let mut selected_groups = Vec::new();
    let mut redundant_groups = Vec::new();
    let mut partial_groups = Vec::new();
    let mut contributions = Vec::with_capacity(groups.len());
    for (group_index, group) in groups.iter().enumerate() {
        let rank_before = basis.len();
        for row in &jacobian[group.first_row..group.first_row + group.row_count] {
            extend_orthonormal_row_basis(&mut basis, row, threshold);
        }
        let next_rank = basis.len();
        let independent = next_rank.saturating_sub(rank_before).min(group.row_count);
        let redundant = group.row_count.saturating_sub(independent);
        contributions.push(ConstraintGroupRankContribution {
            group_index,
            equation_count: group.row_count,
            rank_before,
            rank_after: next_rank,
            independent_equations: independent,
            redundant_equations: redundant,
        });
        if independent == 0 {
            redundant_groups.push(group_index);
        } else {
            selected_groups.push(group_index);
            if redundant > 0 {
                partial_groups.push(group_index)
            }
        }
    }
    let rank = basis.len();
    Ok(GroupedConstraintRankAnalysis {
        rank,
        equation_count: jacobian.len(),
        total_dof,
        remaining_dof: total_dof.saturating_sub(rank),
        redundant_equations: jacobian.len().saturating_sub(rank),
        independent_group_indices: selected_groups,
        redundant_group_indices: redundant_groups,
        partially_redundant_group_indices: partial_groups,
        contributions,
    })
}

/// 以行归一化和两次正交化构造稳定行空间基。
///
/// 单遍处理保持分组优先级语义，复杂度为 `O(mnr)`，避免每加入一个约束组
/// 都重新分解完整 Jacobian。行归一化消除长度、角度等不同残差量纲的影响。
fn extend_orthonormal_row_basis(basis: &mut Vec<Vec<f64>>, row: &[f64], threshold: f64) {
    let original_norm = row.iter().map(|value| value * value).sum::<f64>().sqrt();
    if original_norm <= f64::EPSILON {
        return;
    }
    let mut residual = row
        .iter()
        .map(|value| value / original_norm)
        .collect::<Vec<_>>();
    for _ in 0..2 {
        for direction in basis.iter() {
            let projection = dot(&residual, direction);
            for (value, axis) in residual.iter_mut().zip(direction) {
                *value -= projection * axis;
            }
        }
    }
    let norm = residual
        .iter()
        .map(|value| value * value)
        .sum::<f64>()
        .sqrt();
    if norm > threshold {
        for value in &mut residual {
            *value /= norm;
        }
        basis.push(residual);
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(left, right)| left * right).sum()
}

fn validate(
    jacobian: &[Vec<f64>],
    groups: &[ConstraintRowGroup],
    options: GroupedRankAnalysisOptions,
) -> Result<(), GroupedRankAnalysisError> {
    if !options.relative_tolerance.is_finite() || options.relative_tolerance <= 0.0 {
        return Err(GroupedRankAnalysisError::InvalidTolerance);
    }
    let columns = jacobian.first().map_or(0, Vec::len);
    if jacobian.iter().any(|row| row.len() != columns) {
        return Err(GroupedRankAnalysisError::InvalidJacobian);
    }
    if jacobian.iter().flatten().any(|value| !value.is_finite()) {
        return Err(GroupedRankAnalysisError::NonFiniteJacobian);
    }
    let mut cursor = 0;
    for group in groups {
        if group.row_count == 0 || group.first_row != cursor {
            return Err(GroupedRankAnalysisError::InvalidRowGroups);
        }
        cursor = cursor
            .checked_add(group.row_count)
            .ok_or(GroupedRankAnalysisError::InvalidRowGroups)?;
    }
    if cursor != jacobian.len() {
        return Err(GroupedRankAnalysisError::InvalidRowGroups);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_triangle_constraints_are_not_partially_redundant() {
        // 三条独立线段各有两个端点，共 12 个标量自由度。三组二维重合
        // 闭合轮廓，再加入底边水平和长度，8 个方程应全部贡献独立秩。
        let mut jacobian = vec![vec![0.0; 12]; 8];
        jacobian[0][2] = 1.0;
        jacobian[0][4] = -1.0;
        jacobian[1][3] = 1.0;
        jacobian[1][5] = -1.0;
        jacobian[2][6] = 1.0;
        jacobian[2][8] = -1.0;
        jacobian[3][7] = 1.0;
        jacobian[3][9] = -1.0;
        jacobian[4][10] = 1.0;
        jacobian[4][0] = -1.0;
        jacobian[5][11] = 1.0;
        jacobian[5][1] = -1.0;
        jacobian[6][11] = 1.0;
        jacobian[6][9] = -1.0;
        jacobian[7][10] = 1.0;
        jacobian[7][8] = -1.0;

        let groups = [
            ConstraintRowGroup {
                first_row: 0,
                row_count: 2,
            },
            ConstraintRowGroup {
                first_row: 2,
                row_count: 2,
            },
            ConstraintRowGroup {
                first_row: 4,
                row_count: 2,
            },
            ConstraintRowGroup {
                first_row: 6,
                row_count: 1,
            },
            ConstraintRowGroup {
                first_row: 7,
                row_count: 1,
            },
        ];
        let report = analyze_grouped_constraint_rank(
            &jacobian,
            &groups,
            12,
            GroupedRankAnalysisOptions::default(),
        )
        .expect("闭合三角形 Jacobian 应可完成秩分解");

        assert_eq!(report.rank, 8);
        assert_eq!(report.redundant_equations, 0);
        assert!(report.redundant_group_indices.is_empty());
        assert!(report.partially_redundant_group_indices.is_empty());
    }
}
