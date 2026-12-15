//! XY 面的圆与有向有限圆弧共用解析候选。尺度以 m 表示，t2 仍是原始线参数。
use super::ParametricCurve;
use crate::{
    CurveIntersectionError as Error, CurveIntersectionReport as Report, IntersectionPoint,
    IntersectionType, UnresolvedCurveRegion, UnresolvedReason,
};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::line_incidence::{LineParameterDomain, project_point_parameter_f32};

/// 在圆心局部坐标里先作垂足，再沿单位直线求两根，避免短线平方量与固定阈值比较。
pub(super) fn query(
    curve: &ParametricCurve,
    line: [[f32; 2]; 2],
    domain: LineParameterDomain,
    tolerance: f32,
) -> Result<Report<f32, 1>, Error> {
    let (center, start) = match *curve {
        ParametricCurve::CircularArc { center, start, .. } => {
            curve
                .project_circular_arc(start)
                .map_err(|_| Error::InvalidInput)?;
            (center, start)
        }
        ParametricCurve::Circle { center, rim, .. } => (center, rim),
        _ => return Err(Error::InvalidInput),
    };
    let [a, b] = line.map(|p| p.map(f64::from));
    let [cx, cy] = [f64::from(center.x), f64::from(center.y)];
    let radius = (f64::from(start.x) - cx).hypot(f64::from(start.y) - cy);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy);
    if len == 0. || radius == 0. {
        return Err(Error::InvalidInput);
    }
    let (ux, uy) = (dx / len, dy / len);
    let off = (a[1] - cy) * ux - (a[0] - cx) * uy;
    let gap = radius - off.abs();
    let mut hits: Vec<IntersectionPoint<f32>> = Vec::with_capacity(2);
    let mut reason = UnresolvedReason::UncertifiedCoverage;
    if gap >= -f64::from(tolerance) {
        let h = (gap.max(0.) * (radius + off.abs())).sqrt();
        let count = if h == 0. { 1 } else { 2 };
        for along in [-h, h].into_iter().take(count) {
            let x = cx - uy * off + ux * along;
            let y = cy + ux * off + uy * along;
            let target = XYZ::new(x as f32, y as f32, center.z);
            if !target.x.is_finite() || !target.y.is_finite() {
                return Err(Error::NumericalRange);
            }
            let param = match curve {
                ParametricCurve::CircularArc { .. } => {
                    curve
                        .project_circular_arc(target)
                        .map_err(|_| Error::NumericalRange)?
                        .parameter
                }
                _ => curve.nearest_parameter(target),
            };
            let t = curve.normalized_parameter(param);
            let p = curve.point_at(t);
            if ![t, p.x, p.y].into_iter().all(f32::is_finite) {
                return Err(Error::NonFiniteEvaluation);
            }
            if (f64::from(p.x) - x).hypot(f64::from(p.y) - y) > f64::from(tolerance) {
                // 原生弧外的支撑圆交点不可吸附到端点。保留未认证覆盖。
                if !matches!(curve, ParametricCurve::CircularArc { .. }) || (t != 0. && t != 1.) {
                    reason = UnresolvedReason::ParameterResolution;
                }
                continue;
            }
            let Some(t2) = project_point_parameter_f32([p.x, p.y], line, domain, tolerance)
                .map_err(|_| Error::NumericalRange)?
            else {
                continue;
            };
            if hits.iter().any(|hit| hit.t1 == t) {
                reason = UnresolvedReason::ParameterResolution;
                continue;
            }
            hits.push(IntersectionPoint {
                point: XYZ::new(p.x, p.y, 0.),
                t1: t,
                t2: Some(t2),
                intersection_type: if h == 0. {
                    IntersectionType::Tangent
                } else {
                    IntersectionType::Transversal
                },
            });
        }
    }
    hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
    Ok(Report {
        intersections: hits,
        visited_regions: 1,
        unresolved: vec![UnresolvedCurveRegion {
            ranges: [curve.domain()],
            reason,
        }],
    })
}
