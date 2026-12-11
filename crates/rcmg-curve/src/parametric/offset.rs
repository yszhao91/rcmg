//! 原生参数曲线沿Z×切向的三次Bezier偏移逼近；位置m，参数保持native域。
use super::ParametricCurve;
use crate::{OffsetError, scalar::is_finite};
use alloc::vec::Vec;
use rcmg_core::FloatScalar;
mod fit;
mod jet;

/// 返回真正可编辑的三次Bezier分段，不是显示折线或连续误差证明。
#[derive(Debug, Clone)]
pub struct CurveOffsetApproximation<T = f32> {
    /// 自有分段；每段参数为`[0,1]`，来源不变。
    pub segments: Vec<ParametricCurve<T>>,
    /// 与分段一一对应的来源native参数范围。
    pub parameter_ranges: Vec<(T, T)>,
    /// 所有通过面板的1/4、1/2、3/4最大实测位置误差，单位m。
    pub maximum_error: T,
    /// 全操作完成的原Curve Jet求值数。
    pub evaluations: usize,
}
/// 三次表示的逼近选项；不与折线OffsetSampling的输出语义混用。
#[derive(Debug, Clone, Copy)]
pub struct CubicOffsetOptions<T> {
    /// 面板样点误差请求，m；有限正值，不是连续证书。
    pub tolerance: T,
    /// 所有输出Bezier控制点总数；每段4点，共享端点仍重复计费。
    pub max_output_points: usize,
    /// 所有原Jet求值数，跨初始面板累计。
    pub max_evaluations: usize,
    /// 每个初始面板的最大二分深度；0可仅检查面板，最多64。
    pub max_depth: u8,
}
impl<T: FloatScalar> CubicOffsetOptions<T> {
    /// 使用显式m容差与有限默认预算：16384控制点、100000 Jet、16层。
    pub fn new(tolerance: T) -> Self {
        Self {
            tolerance,
            max_output_points: 16384,
            max_evaluations: 100000,
            max_depth: 16,
        }
    }
}
impl<T: FloatScalar> ParametricCurve<T> {
    /// 原XY左向偏移，f32/f64同一正文，Z坐标保持原曲线；零距离不需要法向。
    /// 原生Jet、采样误差及固定默认预算见CubicOffsetOptions；失败不返回部分分段。
    pub fn offset_2d(
        &self,
        distance: T,
        tolerance: T,
    ) -> Result<CurveOffsetApproximation<T>, OffsetError> {
        self.offset_2d_with(distance, CubicOffsetOptions::new(tolerance), |_| true)
    }
    /// 使用原生m距离、明确累计预算和取消回调生成自有Bezier分段。
    /// 非零距离要求Z×原切向非零；斜空间曲线也只沿此单位方向偏移，不改原Z。
    /// control在每次Jet前得到已完成计数，false立即取消；不保证回调内部成本。
    pub fn offset_2d_with(
        &self,
        distance: T,
        options: CubicOffsetOptions<T>,
        control: impl FnMut(usize) -> bool,
    ) -> Result<CurveOffsetApproximation<T>, OffsetError> {
        if !self.is_valid() {
            return Err(OffsetError::InvalidDomain);
        }
        if !is_finite(distance)
            || !is_finite(options.tolerance)
            || options.tolerance <= T::ZERO
            || options.max_output_points < 4
            || options.max_evaluations == 0
            || options.max_depth > 64
        {
            return Err(OffsetError::InvalidOptions);
        }
        let (start, end) = self.domain();
        if !is_finite(start) || !is_finite(end) || start >= end {
            return Err(OffsetError::InvalidDomain);
        }
        let seeds = match self {
            Self::Line { .. } => 1,
            Self::Bezier { control_points } | Self::BSpline { control_points, .. } => {
                control_points.len().clamp(2, 32)
            }
            Self::Circle { .. } | Self::Ellipse { .. } => 8,
            _ => 4,
        };
        fit::approximate(self, distance, options, control, seeds)
    }
}
#[cfg(test)]
#[path = "offset_tests.rs"]
mod tests;
