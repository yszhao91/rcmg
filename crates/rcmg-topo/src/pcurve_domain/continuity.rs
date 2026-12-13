//! 参数环接点的空间误差认证，与二维分类容差分开。
use super::*;
use rcmg_scalar::Interval64;
#[cfg(test)]
mod tests;

/// 原曲面在参数域内的空间偏导范数上界，只用于接点连续性。
/// 每轴速度为长度/原生参数，`geometric_tolerance`使用相同长度单位。
/// 调用方须提供完整域上界，不能拿渲染采样或单点切线代替。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PCurveContinuityBudget {
    /// U/V两轴空间速度的保守上界；允许非等距、非正交参数框。
    pub parameter_speeds: [f64; 2],
    /// 接点的原三维几何预算，不扩大域分类的二维边界带。
    pub geometric_tolerance: f64,
}
impl PCurveContinuityBudget {
    fn validate(self) -> Result<(), PCurveDomainError> {
        if self
            .parameter_speeds
            .iter()
            .any(|v| !v.is_finite() || *v <= 0.)
            || !self.geometric_tolerance.is_finite()
            || self.geometric_tolerance <= 0.
        {
            return Err(PCurveDomainError::InvalidTolerance);
        }
        Ok(())
    }
    /// 只在向外舍入的空间距离上界不超预算时认证接点；false表示未获证书。
    pub fn certifies_gap(self, a: [f32; 2], b: [f32; 2]) -> bool {
        if self.validate().is_err() {
            return false;
        }
        let point = |v: f64| Interval64::point(v).ok();
        let Some(mut sum) = point(0.) else {
            return false;
        };
        for i in 0..2 {
            let (Some(a), Some(b), Some(speed)) = (
                point(a[i] as f64),
                point(b[i] as f64),
                point(self.parameter_speeds[i]),
            ) else {
                return false;
            };
            let difference = a.sub_outward(b);
            let Some(gap) = point(difference.lower().abs().max(difference.upper().abs())) else {
                return false;
            };
            sum = sum.add_outward(gap.mul_outward(speed));
        }
        sum.upper() <= self.geometric_tolerance
    }
}

impl ExactParameterFaceDomain {
    /// 保留原二维细分/分类预算，仅给环接点增加真实空间连续性认证。
    /// 不改pcurve、来源或参数；不支持的曲面仍由调用方使用原入口并保持未认证状态。
    pub fn tessellate_periodic_with_continuity(
        &self,
        options: PCurveDomainOptions,
        u_period: f32,
        continuity: PCurveContinuityBudget,
    ) -> Result<TessellatedParameterFace, PCurveDomainError> {
        options.validate()?;
        continuity.validate()?;
        let u_period = if u_period.is_finite() && u_period > 0. {
            u_period
        } else {
            0.
        };
        let mut options = resolved_options(&self.outer, options);
        for hole in &self.holes {
            options = resolved_options(hole, options);
        }
        let outer = tessellation::tessellate_loop_with_continuity(
            &self.outer,
            options,
            u_period,
            Some(continuity),
        )?;
        let holes = self
            .holes
            .iter()
            .map(|hole| {
                tessellation::tessellate_loop_with_continuity(
                    hole,
                    options,
                    u_period,
                    Some(continuity),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(TessellatedParameterFace::new(
            outer,
            holes,
            options.tolerance,
        ))
    }
}
