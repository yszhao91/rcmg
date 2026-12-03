//! 点云数据投影和原数值内核的诊断适配，不实现新的分解算法。
use rcmg_core::XYZ;
use rcmg_linalg::{DenseMatrix, DenseSvd, DenseSvdOptions};

/// 点云估计/配准的明确失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointCloudError {
    /// 少于三个采样点，不能估计平面或刚体旋转。
    InsufficientPoints,
    /// 点坐标包含 NaN 或无穷。
    NonFiniteInput,
    /// 迭代次数为零或容差非正/非有限。
    InvalidOptions,
    /// 重合、共线或重特征方向使请求的结果不唯一。
    Degenerate,
    /// 原 SVD 在其扫描预算内未收敛。
    NoConvergence,
    /// 分解结果或输出无法以公开数值类型表示。
    NumericalFailure,
}

impl core::fmt::Display for PointCloudError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::InsufficientPoints => "点云至少需要三个点",
            Self::NonFiniteInput => "点云包含非有限坐标",
            Self::InvalidOptions => "点云迭代额度或容差非法",
            Self::Degenerate => "点云几何退化或方向不唯一",
            Self::NoConvergence => "点云数值分解未在预算内收敛",
            Self::NumericalFailure => "点云数值结果无法以公开类型表示",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for PointCloudError {}

pub(super) fn finite(p: XYZ<f64>) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}
pub(super) fn promote(p: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z))
}

/// 去中心化与统一尺度，避免世界坐标和极小特征造成分解溢出。
pub(super) fn frame(points: &[XYZ<f64>]) -> Result<(XYZ<f64>, f64), PointCloudError> {
    if points.len() < 3 {
        return Err(PointCloudError::InsufficientPoints);
    }
    if points.iter().any(|&p| !finite(p)) {
        return Err(PointCloudError::NonFiniteInput);
    }
    let anchor = points[0];
    let center = anchor
        + points
            .iter()
            .fold(XYZ::new(0.0, 0.0, 0.0), |sum, &p| sum + (p - anchor))
            / points.len() as f64;
    let scale = points
        .iter()
        .map(|&p| {
            let d = p - center;
            d.x.abs().max(d.y.abs()).max(d.z.abs())
        })
        .fold(0.0_f64, f64::max);
    if scale == 0.0 {
        return Err(PointCloudError::Degenerate);
    }
    Ok((center, scale))
}

pub(super) fn decompose(matrix: &DenseMatrix) -> Result<DenseSvd, PointCloudError> {
    let result = DenseSvd::decompose(matrix, DenseSvdOptions::default())
        .map_err(|_| PointCloudError::NumericalFailure)?;
    if !result.converged() {
        return Err(PointCloudError::NoConvergence);
    }
    if result.singular_values().iter().any(|v| !v.is_finite()) {
        return Err(PointCloudError::NumericalFailure);
    }
    Ok(result)
}
