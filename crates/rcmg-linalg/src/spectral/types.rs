//! 谱分解资格与收敛信息；候选、收敛和机器精度分别记录。
use rcmg_core::FloatScalar;

/// 固定和动态谱分解共用的错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpectralError {
    /// 输入和工作缓冲区尺寸不匹配。
    DimensionMismatch,
    /// 非正/非有限/不小于1的相对容差，或零迭代额度。
    InvalidOptions,
    /// 输入矩阵包含 NaN 或无穷。
    NonFiniteInput,
    /// 对称分解输入未满足声明精度下的对称性。
    NotSymmetric,
    /// 输入动态范围或最终谱无法由当前标量安全表示。
    NumericalRange,
    /// 固定结果入口在预算内未达到有效精度。
    NoConvergence,
}
impl core::fmt::Display for SpectralError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::DimensionMismatch => "谱分解尺寸不匹配",
            Self::InvalidOptions => "谱分解额度或相对容差非法",
            Self::NonFiniteInput => "谱分解输入包含非有限值",
            Self::NotSymmetric => "特征分解输入不是数值对称矩阵",
            Self::NumericalRange => "谱分解超出当前标量可表达范围",
            Self::NoConvergence => "谱分解未在预算内收敛",
        })
    }
}
impl core::error::Error for SpectralError {}

/// 分解的实际数值资格；不把用户请求低于机器精度解释为已达到请求。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpectralDiagnostics<T: FloatScalar> {
    /// 实际扫描次数。
    pub sweeps: usize,
    /// 是否达到下述有效精度。
    pub converged: bool,
    /// 用户请求的相对精度。
    pub requested_relative_tolerance: T,
    /// 实际阈值为请求与8倍工作标量机器精度中的较大者。
    pub effective_relative_tolerance: T,
    /// SVD为非零列最大相关系数；Eigen为缩放后最大非对角元素。
    pub residual: T,
    /// SVD数值消元置零的列范数之和（原输入单位），不包含其它舍入误差。
    pub discarded_column_norm_sum: T,
}
