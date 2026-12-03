//! 参数域索引的公共数据与错误类型。

use core::fmt;

use rcmg_scalar::Interval64;

use crate::IntervalTreeError;

/// 曲面参数域中的一个稳定 Patch。
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceParameterPatch<I> {
    /// Patch 稳定标识。
    pub id: I,
    /// U 方向闭区间。
    pub u: Interval64,
    /// V 方向闭区间。
    pub v: Interval64,
}

impl<I> SurfaceParameterPatch<I> {
    /// 创建曲面参数 Patch。
    pub const fn new(id: I, u: Interval64, v: Interval64) -> Self {
        Self { id, u, v }
    }
}

/// 参数域索引构建错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterDomainError {
    /// U 或曲线参数区间索引构建失败。
    PrimaryInterval(IntervalTreeError),
    /// V 参数区间索引构建失败。
    SecondaryInterval(IntervalTreeError),
}

impl fmt::Display for ParameterDomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PrimaryInterval(error) => write!(formatter, "主参数区间索引构建失败: {error}"),
            Self::SecondaryInterval(error) => write!(formatter, "次参数区间索引构建失败: {error}"),
        }
    }
}
