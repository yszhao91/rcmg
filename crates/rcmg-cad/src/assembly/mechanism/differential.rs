//! 约束 Jacobian 上的速度与加速度一致性求解。

use alloc::{string::{String, ToString}, vec::Vec};
use rcmg_linalg::{DenseRankOptions, analyze_dense_rank};

use super::nonlinear;

pub(super) struct DifferentialOutcome {
    pub velocities: Vec<f64>,
    pub accelerations: Vec<f64>,
    pub rank: usize,
    pub velocity_residual: f64,
    pub acceleration_residual: f64,
}

pub(super) fn solve(
    prescribed_velocities: &[f64],
    prescribed_accelerations: &[f64],
    fixed: &[bool],
    jacobian: &[Vec<f64>],
    curvature: &[f64],
) -> Result<DifferentialOutcome, String> {
    if prescribed_velocities.len() != prescribed_accelerations.len()
        || prescribed_velocities.len() != fixed.len()
        || jacobian.len() != curvature.len()
        || jacobian.iter().any(|row| row.len() != fixed.len())
    { return Err("机构微分状态维数不一致".into()); }
    let unknown = (0..fixed.len()).filter(|index| !fixed[*index]).collect::<Vec<_>>();
    let matrix = jacobian.iter().map(|row| unknown.iter().map(|index| row[*index]).collect()).collect::<Vec<Vec<f64>>>();
    let mut velocities = prescribed_velocities.to_vec();
    let velocity_rhs = jacobian.iter().map(|row| -row.iter().enumerate()
        .filter(|(index, _)| fixed[*index]).map(|(index, value)| value * velocities[index]).sum::<f64>()).collect::<Vec<_>>();
    if !unknown.is_empty() {
        let solution = nonlinear::least_squares(&matrix, &velocity_rhs)
            .ok_or_else(|| "机构速度方程无法获得稳定最小二乘解".to_string())?;
        for (index, value) in unknown.iter().zip(solution) { velocities[*index] = value; }
    }
    let mut accelerations = prescribed_accelerations.to_vec();
    let acceleration_rhs = jacobian.iter().zip(curvature).map(|(row, curvature)| -curvature
        - row.iter().enumerate().filter(|(index, _)| fixed[*index])
            .map(|(index, value)| value * accelerations[index]).sum::<f64>()).collect::<Vec<_>>();
    if !unknown.is_empty() {
        let solution = nonlinear::least_squares(&matrix, &acceleration_rhs)
            .ok_or_else(|| "机构加速度方程无法获得稳定最小二乘解".to_string())?;
        for (index, value) in unknown.iter().zip(solution) { accelerations[*index] = value; }
    }
    let velocity_error = matrix_vector(jacobian, &velocities);
    let mut acceleration_error = matrix_vector(jacobian, &accelerations);
    for (value, extra) in acceleration_error.iter_mut().zip(curvature) { *value += extra; }
    let rank = analyze_dense_rank(&matrix, DenseRankOptions { relative_tolerance: 1.0e-10 })
        .map_err(|error| format!("机构 Jacobian 秩分析失败：{error}"))?.rank;
    Ok(DifferentialOutcome { velocities, accelerations, rank,
        velocity_residual: norm_inf(&velocity_error), acceleration_residual: norm_inf(&acceleration_error) })
}

fn matrix_vector(matrix: &[Vec<f64>], vector: &[f64]) -> Vec<f64> {
    matrix.iter().map(|row| row.iter().zip(vector).map(|(a, b)| a * b).sum()).collect()
}

fn norm_inf(values: &[f64]) -> f64 { values.iter().map(|value| value.abs()).fold(0.0, f64::max) }
