//! 同一原生参数域内的正面积相交准入；只组合原边界求交、定位及内部探针。
use super::{ParameterFaceLocation, TessellatedParameterFace};
use alloc::{vec, vec::Vec};
use core::fmt;

/// 参数面内部相交不能在当前有限预算内确证。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterInteriorOverlapError {
    /// 坐标、环或容差无效。
    InvalidInput,
    /// 两面边界候选对超出本查询预算。
    ComplexityLimit,
    /// 域没有可靠的严格内部探针，不能把未知当作不相交。
    Indeterminate,
}
impl fmt::Display for ParameterInteriorOverlapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "参数内部相交输入无效",
            Self::ComplexityLimit => "参数内部相交超过边界候选预算",
            Self::Indeterminate => "参数面没有可确证内部探针",
        })
    }
}

impl TessellatedParameterFace {
    /// 判断两个已验证简单多边形域是否有严格内部相交；纯共边/点接触为false。
    /// 两域必须处于同一参数坐标系，不处理周期副本。容差采用两者较大值。
    /// 总边数≤16384且边界候选对≤1048576；不确定时显式失败。
    pub fn interiors_overlap(&self, other: &Self) -> Result<bool, ParameterInteriorOverlapError> {
        let count =
            |domain: &Self| domain.outer.len() + domain.holes.iter().map(Vec::len).sum::<usize>();
        let (first, second) = (count(self), count(other));
        let valid = |domain: &Self| {
            domain.tolerance.is_finite()
                && domain.tolerance > 0.
                && domain.outer.len() >= 3
                && domain.holes.iter().all(|ring| ring.len() >= 3)
                && domain.boundary_samples().flatten().all(f32::is_finite)
        };
        if !valid(self) || !valid(other) {
            return Err(ParameterInteriorOverlapError::InvalidInput);
        }
        if first + second > 16_384 || first.saturating_mul(second) > 1_048_576 {
            return Err(ParameterInteriorOverlapError::ComplexityLimit);
        }
        let tolerance = self.tolerance.max(other.tolerance);
        for (boundary, domain) in [(self, other), (other, self)] {
            for ring in core::iter::once(&boundary.outer).chain(&boundary.holes) {
                for index in 0..ring.len() {
                    let start = ring[index];
                    let end = ring[(index + 1) % ring.len()];
                    let mut cuts = vec![0., 1.];
                    cuts.extend(domain.segment_crossings(start, end, 0.));
                    cuts.sort_by(f32::total_cmp);
                    for interval in cuts.windows(2) {
                        if interval[1] <= interval[0] {
                            continue;
                        }
                        let t = (f64::from(interval[0]) + f64::from(interval[1])) * 0.5;
                        let point = core::array::from_fn(|axis| {
                            (f64::from(start[axis])
                                + (f64::from(end[axis]) - f64::from(start[axis])) * t)
                                as f32
                        });
                        if point.iter().any(|v| !v.is_finite()) {
                            return Err(ParameterInteriorOverlapError::InvalidInput);
                        }
                        if domain.classify_with_tolerance(point, tolerance)
                            == ParameterFaceLocation::Inside
                        {
                            return Ok(true);
                        }
                    }
                }
            }
            let point = boundary
                .interior_point()
                .ok_or(ParameterInteriorOverlapError::Indeterminate)?;
            if domain.classify_with_tolerance(point, tolerance) == ParameterFaceLocation::Inside {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests;
