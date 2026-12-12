//! 非线性候选复用已有平面搜索与Geometry线性参数投影；不签未获证全域。
use super::super::{planar_pair::Planar, sample_count};
use super::*;
use crate::IntersectionPoint;
use crate::{Curve, curve_plane_intersection};
use rcmg_core::XYZ;
use rcmg_geometry::{Plane, line_incidence::project_point_parameter_f32};

// 仅借用同一原曲线的一段搜索域，不改变作者参数或建立第二曲线数据。
struct Region<'a, 'b> {
    curve: &'a Planar<'b, f64>,
    range: (f64, f64),
}
impl Curve<f64> for Region<'_, '_> {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        self.curve.evaluate(t)
    }
    fn derivative(&self, t: f64) -> XYZ<f64> {
        self.curve.derivative(t)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        self.curve.tangent(t)
    }
    fn parameter_range(&self) -> (f64, f64) {
        self.range
    }
}
pub(super) fn query(
    curve: &ParametricCurve,
    line: [[f32; 2]; 2],
    domain: LineParameterDomain,
    tolerance: f32,
) -> Result<Report<f32, 1>, Error> {
    // 原f32控制系数精确提升到同一泛型模型；减法/归一化只为搜索，不用来签精确线证书。
    let wide = curve.map_scalar(|v| f64::from(*v));
    let projected = Planar(&wide);
    let [a, b] = line.map(|p| p.map(f64::from));
    let plane = Plane {
        origin: XYZ::new(a[0], a[1], 0.),
        normal: XYZ::new(a[1] - b[1], b[0] - a[0], 0.),
    };
    let range = wide.domain();
    let mut candidates = Vec::new();
    let mut visited = 0;
    if projected.conservative_bounds(range).is_some() {
        let query = curve_plane_intersection(&projected, &plane, f64::from(tolerance))?;
        candidates.extend(query.intersections);
        visited += query.visited_regions;
    } else {
        // 原采样预算只用于候选域；每域沿同一个公共有界平面精化，不能据此排除其它根。
        let count = sample_count(curve);
        for index in 0..count {
            let value = |i: usize| range.0 + (range.1 - range.0) * (i as f64 / count as f64);
            let region = Region {
                curve: &projected,
                range: (value(index), value(index + 1)),
            };
            let query = curve_plane_intersection(&region, &plane, f64::from(tolerance))?;
            candidates.extend(query.intersections);
            visited += query.visited_regions;
        }
    }
    let mut hits: Vec<IntersectionPoint<f32>> = Vec::new();
    let mut resolution = false;
    for candidate in candidates {
        // 沿原表示唯一周期政策认领接缝，不按空间epsilon合并不同原生根。
        let t = curve.normalized_parameter(candidate.t1 as f32);
        if !t.is_finite() {
            return Err(Error::NumericalRange);
        }
        let point = curve.point_at(t);
        if ![point.x, point.y, point.z].into_iter().all(f32::is_finite) {
            return Err(Error::NonFiniteEvaluation);
        }
        let rounding = rcmg_core::reduction::norm(
            [
                f64::from(point.x) - candidate.point.x,
                f64::from(point.y) - candidate.point.y,
            ]
            .into_iter(),
        );
        if rounding > f64::from(tolerance) {
            resolution = true;
            continue;
        }
        let parameter = project_point_parameter_f32([point.x, point.y], line, domain, tolerance)
            .map_err(|_| Error::NumericalRange)?;
        let Some(line_t) = parameter else { continue };
        if hits.iter().any(|old| old.t1 == t) {
            continue;
        }
        hits.push(IntersectionPoint {
            point: XYZ::new(point.x, point.y, 0.),
            t1: t,
            t2: Some(line_t),
            intersection_type: candidate.intersection_type,
        });
    }
    hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
    Ok(Report {
        intersections: hits,
        visited_regions: visited,
        unresolved: vec![UnresolvedCurveRegion {
            ranges: [curve.domain()],
            reason: if resolution {
                UnresolvedReason::ParameterResolution
            } else {
                UnresolvedReason::UncertifiedCoverage
            },
        }],
    })
}
