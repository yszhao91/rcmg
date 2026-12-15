//! 旧二维曲线对入口的检查合同；采样只是候选，不是全域无交证书。
use super::{
    ParametricCurve, analytic, sample_count, sampled_parameters, segment_closest,
    segment_intersection,
};
use crate::{
    Curve, CurveIntersectionError as Error, CurveIntersectionReport as Report, IntersectionPoint,
    UnresolvedCurveRegion, UnresolvedReason,
};
use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};
mod lines;

impl ParametricCurve {
    /// 在原曲线的XY投影求交，坐标/容差为m，结果Z固定为0；原Z仍须有限。
    ///
    /// Line-Line复用Geometry认证关系；其它表示保留原解析/分段候选，完整原生域
    /// 始终标记未认证，空候选不能解释为Disjoint。固定分段上限384，每对最多147456片对。
    /// 原生参数不重映射，不将此二维入口当成三维空间求交。
    pub fn intersections_with(&self, other: &Self, tolerance: f32) -> Result<Report<f32>, Error> {
        if !tolerance.is_finite() || tolerance <= 0. || !self.is_valid() || !other.is_valid() {
            return Err(Error::InvalidInput);
        }
        if let Some(report) = lines::query(self, other, tolerance)? {
            return Ok(report);
        }
        let a = samples(self)?;
        let b = samples(other)?;
        let mut seeds = Vec::new();
        let visited_regions;
        if let Some(hits) = analytic::intersections(self, other, tolerance)? {
            seeds.extend(hits);
            visited_regions = 1;
        } else {
            visited_regions = (a.len() - 1) * (b.len() - 1);
            for aa in a.windows(2) {
                for bb in b.windows(2) {
                    let hit = segment_intersection(aa[0].1, aa[1].1, bb[0].1, bb[1].1, tolerance)
                        .or_else(|| {
                            segment_closest(aa[0].1, aa[1].1, bb[0].1, bb[1].1)
                                .filter(|(_, _, d)| *d <= tolerance * 4.)
                                .map(|(u, v, _)| (u, v))
                        });
                    if let Some((u, v)) = hit {
                        seeds.push([lerp(aa[0].0, aa[1].0, u), lerp(bb[0].0, bb[1].0, v)]);
                    }
                }
            }
        }
        let mut intersections: Vec<IntersectionPoint<f32>> = Vec::new();
        for seed in seeds {
            let Some(hit) = crate::intersection::refine_from_seed(
                &Planar(self),
                &Planar(other),
                [self.domain(), other.domain()],
                seed,
                tolerance,
                32,
                false,
            )?
            else {
                continue;
            };
            if !intersections
                .iter()
                .any(|old| distance(old.point, hit.point) <= tolerance)
            {
                intersections.push(hit);
            }
        }
        intersections.sort_by(|a, b| a.t1.total_cmp(&b.t1));
        Ok(Report {
            intersections,
            unresolved: vec![UnresolvedCurveRegion {
                ranges: [self.domain(), other.domain()],
                reason: UnresolvedReason::UncertifiedCoverage,
            }],
            visited_regions,
        })
    }
}

pub(super) fn samples(curve: &ParametricCurve) -> Result<Vec<(f32, XYZ<f32>)>, Error> {
    let samples = sampled_parameters(curve, sample_count(curve));
    for &(t, point) in &samples {
        let derivative = curve.jet(t).first;
        if !finite(point) || !finite(derivative) {
            return Err(Error::NonFiniteEvaluation);
        }
    }
    Ok(samples.into_iter().map(|(t, p)| (t, xy(p))).collect())
}

/// 借用原表示的XY投影，不复制控制点、不建立第二份曲线数据。
pub(super) struct Planar<'a, T = f32>(pub(super) &'a ParametricCurve<T>);
impl<T: FloatScalar> Curve<T> for Planar<'_, T> {
    fn evaluate(&self, t: T) -> XYZ<T> {
        xy(self.0.point_at(t))
    }
    fn derivative(&self, t: T) -> XYZ<T> {
        xy(self.0.jet(t).first)
    }
    fn tangent(&self, t: T) -> XYZ<T> {
        self.derivative(t).normalize()
    }
    fn conservative_bounds(&self, range: (T, T)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        self.0
            .conservative_bounds(range)
            .map(|(a, b)| (xy(a), xy(b)))
    }
    fn parameter_range(&self) -> (T, T) {
        self.0.domain()
    }
}
fn xy<T: FloatScalar>(p: XYZ<T>) -> XYZ<T> {
    XYZ::new(p.x, p.y, T::zero())
}
fn finite(p: XYZ<f32>) -> bool {
    [p.x, p.y, p.z].into_iter().all(f32::is_finite)
}
fn distance(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    rcmg_core::reduction::norm([a.x - b.x, a.y - b.y].into_iter())
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a * (1. - t) + b * t
}
