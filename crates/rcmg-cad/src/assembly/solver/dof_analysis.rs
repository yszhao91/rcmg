//! 装配自由度、数值秩、冗余与线性化冲突分析。

use super::*;
use rcmg_linalg::{
    DenseMatrix, DensePivotedQr, DenseRankOptions, DenseRankReport, analyze_dense_rank,
};

const RANK_TOLERANCE: f64 = 1.0e-6;

impl AssemblySolver {
    /// 使用默认 SVD 方法分析当前装配自由度。
    pub fn analyze_dof(&self, assembly: &Assembly) -> AssemblyResult<DOFAnalysis> {
        self.analyze_dof_with_method(assembly, RankAnalysisMethod::SVD)
    }

    /// 对求解器实际使用的多行残差 Jacobian 进行秩分析。
    pub fn analyze_dof_with_method(
        &self,
        assembly: &Assembly,
        method: RankAnalysisMethod,
    ) -> AssemblyResult<DOFAnalysis> {
        let movable_components = assembly
            .get_all_components()
            .iter()
            .filter(|component| assembly.component_participates_in_active_solve(component.id))
            .map(|component| component.id)
            .collect::<Vec<_>>();
        let mates = assembly
            .get_all_mates()
            .iter()
            .filter(|mate| assembly.is_mate_effectively_enabled(mate.id))
            .map(|mate| (*mate).clone())
            .collect::<Vec<_>>();

        let mut residuals = Vec::new();
        let mut row_mate_ids = Vec::new();
        for mate in &mates {
            let block = self.compute_mate_residual_block(assembly, mate)?;
            row_mate_ids.extend(core::iter::repeat_n(mate.id.0, block.len()));
            residuals.extend(block);
        }
        let jacobian = self.build_global_jacobian(assembly, &mates, &movable_components)?;
        if jacobian.len() != residuals.len() || row_mate_ids.len() != residuals.len() {
            return Err(AssemblyError::SolveFailed(
                "残差、Jacobian 与配合行归属维数不一致".into(),
            ));
        }

        let svd = rank_report(&jacobian)?;
        let (qr_rank, permutation) = row_pivot_order(&jacobian)?;
        let rank = match method {
            RankAnalysisMethod::SVD => svd.rank,
            RankAnalysisMethod::QR => qr_rank,
        };
        let split = rank.min(permutation.len());
        let mut independent_constraints = permutation[..split].to_vec();
        let mut redundant_constraints = permutation[split..].to_vec();
        independent_constraints.sort_unstable();
        redundant_constraints.sort_unstable();

        let total_dof = movable_components.len() * 6;
        let remaining_dof = total_dof.saturating_sub(rank);
        let augmented_rank = rank_report(&augmented_rows(&jacobian, &residuals))?.rank;
        let overconstraint_degree = augmented_rank.saturating_sub(rank);
        let constraint_ids = mates.iter().map(|mate| mate.id.0).collect::<Vec<_>>();
        let redundant_constraint_ids =
            redundant_mates(&jacobian, &row_mate_ids, &constraint_ids, rank)?;
        let independent_constraint_ids = constraint_ids
            .iter()
            .copied()
            .filter(|id| !redundant_constraint_ids.contains(id))
            .collect();
        let conflicting_constraint_ids = conflicting_mates(
            &jacobian,
            &residuals,
            &row_mate_ids,
            &constraint_ids,
            overconstraint_degree,
        )?;
        let status = if overconstraint_degree > 0 {
            DOFStatus::OverConstrained(overconstraint_degree)
        } else if remaining_dof > 0 {
            DOFStatus::UnderConstrained(remaining_dof)
        } else {
            DOFStatus::FullyConstrained
        };

        Ok(DOFAnalysis {
            total_dof,
            constrained_dof: rank,
            remaining_dof,
            status,
            rank,
            constraint_count: mates.len(),
            equation_count: jacobian.len(),
            redundant_constraints,
            independent_constraints,
            constraint_ids,
            redundant_constraint_ids,
            independent_constraint_ids,
            conflicting_constraint_ids,
            overconstraint_degree,
            underconstraint_degree: remaining_dof,
            method_used: Some(method),
            singular_values: Some(
                svd.singular_values
                    .iter()
                    .map(|value| *value as f32)
                    .collect(),
            ),
            condition_number: finite_f32(svd.effective_condition_number),
            rank_threshold: svd.rank_threshold as f32,
            max_residual: residuals
                .iter()
                .map(|value| value.abs())
                .fold(0.0, f32::max),
            decomposition_converged: svd.decomposition_converged,
        })
    }

    /// 返回可移除而不降低矩阵秩的配合在活动配合数组中的索引。
    pub fn detect_redundant_constraints(&self, assembly: &Assembly) -> AssemblyResult<Vec<usize>> {
        let analysis = self.analyze_dof(assembly)?;
        Ok(analysis
            .constraint_ids
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                analysis
                    .redundant_constraint_ids
                    .contains(id)
                    .then_some(index)
            })
            .collect())
    }
}

fn rank_report(rows: &[Vec<f32>]) -> AssemblyResult<DenseRankReport> {
    let rows = rows
        .iter()
        .map(|row| row.iter().map(|value| *value as f64).collect())
        .collect::<Vec<Vec<f64>>>();
    analyze_dense_rank(
        &rows,
        DenseRankOptions {
            relative_tolerance: RANK_TOLERANCE,
        },
    )
    .map_err(|error| {
        AssemblyError::SolveFailed(alloc::format!("装配 Jacobian 秩分析失败: {error}"))
    })
}

fn row_pivot_order(rows: &[Vec<f32>]) -> AssemblyResult<(usize, Vec<usize>)> {
    if rows.is_empty() {
        return Ok((0, Vec::new()));
    }
    if rows[0].is_empty() {
        return Ok((0, (0..rows.len()).collect()));
    }
    let rows = rows
        .iter()
        .map(|row| row.iter().map(|value| f64::from(*value)).collect())
        .collect::<Vec<Vec<f64>>>();
    let matrix = DenseMatrix::from_rows(&rows).map_err(|error| {
        AssemblyError::SolveFailed(alloc::format!("装配 Jacobian 维数非法: {error}"))
    })?;
    let factor =
        DensePivotedQr::decompose(&matrix.transpose(), RANK_TOLERANCE).map_err(|error| {
            AssemblyError::SolveFailed(alloc::format!("装配 Jacobian QR 失败: {error}"))
        })?;
    Ok((factor.rank(), factor.column_permutation().to_vec()))
}

fn augmented_rows(jacobian: &[Vec<f32>], residuals: &[f32]) -> Vec<Vec<f32>> {
    jacobian
        .iter()
        .zip(residuals)
        .map(|(row, residual)| {
            let mut augmented = row.clone();
            augmented.push(-*residual);
            augmented
        })
        .collect()
}

fn redundant_mates(
    jacobian: &[Vec<f32>],
    row_mate_ids: &[u64],
    mate_ids: &[u64],
    rank: usize,
) -> AssemblyResult<Vec<u64>> {
    let mut redundant = Vec::new();
    for mate_id in mate_ids {
        let rows = jacobian
            .iter()
            .zip(row_mate_ids)
            .filter_map(|(row, row_id)| (row_id != mate_id).then_some(row.clone()))
            .collect::<Vec<_>>();
        if rank_report(&rows)?.rank == rank {
            redundant.push(*mate_id);
        }
    }
    Ok(redundant)
}

fn conflicting_mates(
    jacobian: &[Vec<f32>],
    residuals: &[f32],
    row_mate_ids: &[u64],
    mate_ids: &[u64],
    inconsistency_degree: usize,
) -> AssemblyResult<Vec<u64>> {
    if inconsistency_degree == 0 {
        return Ok(Vec::new());
    }
    let mut conflicts = Vec::new();
    for mate_id in mate_ids {
        let retained = row_mate_ids
            .iter()
            .enumerate()
            .filter_map(|(index, row_id)| (row_id != mate_id).then_some(index))
            .collect::<Vec<_>>();
        let rows = retained
            .iter()
            .map(|index| jacobian[*index].clone())
            .collect::<Vec<_>>();
        let values = retained
            .iter()
            .map(|index| residuals[*index])
            .collect::<Vec<_>>();
        let rank = rank_report(&rows)?.rank;
        let augmented_rank = rank_report(&augmented_rows(&rows, &values))?.rank;
        if augmented_rank.saturating_sub(rank) < inconsistency_degree {
            conflicts.push(*mate_id);
        }
    }
    Ok(conflicts)
}

fn finite_f32(value: f64) -> Option<f32> {
    value.is_finite().then_some(value as f32)
}
