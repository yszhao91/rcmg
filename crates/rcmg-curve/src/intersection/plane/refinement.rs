//! 有界叶内的候选：只用明确异号维护括区，最终由同一向外平面残差复验。
use super::super::types::{CurveIntersectionError, IntersectionPoint, IntersectionType};
use super::evaluation::{PlaneEvaluation, sign, within};
use crate::operations::Curve;
use rcmg_core::FloatScalar;

pub(super) fn candidate<T: FloatScalar>(
    curve: &dyn Curve<T>,
    plane: &PlaneEvaluation,
    mut range: (T, T),
    tolerance: f64,
    iterations: usize,
) -> Result<Option<IntersectionPoint<T>>, CurveIntersectionError> {
    // 同号近零不是根：非括区候选还要求逐点向外界不能排除零。
    // 留出空间覆盖/去重的余量；最终候选残差严格于调用者m容差，不抬高请求。
    let tolerance = tolerance * 0.125;
    let mut left = plane.at(curve.evaluate(range.0))?;
    let mut right = plane.at(curve.evaluate(range.1))?;
    for _ in 0..iterations {
        let middle = T::from_f64(range.0.value().midpoint(range.1.value()));
        let bracketed = sign(left) * sign(right) == -1;
        for (t, value) in [(range.0, left), (range.1, right)] {
            if within(value, tolerance) && (bracketed || sign(value) == 0) {
                return Ok(Some(hit(curve, plane, t)?));
            }
        }
        if middle <= range.0 || middle >= range.1 {
            return Ok(None);
        }
        let value = plane.at(curve.evaluate(middle))?;
        if within(value, tolerance) && (bracketed || sign(value) == 0) {
            return Ok(Some(hit(curve, plane, middle)?));
        }
        let (a, b, m) = (sign(left), sign(right), sign(value));
        if a == 0 || b == 0 || a == b || m == 0 {
            return Ok(None);
        }
        if a == m {
            range.0 = middle;
            left = value;
        } else {
            range.1 = middle;
            right = value;
        }
    }
    Ok(None)
}
fn hit<T: FloatScalar>(
    curve: &dyn Curve<T>,
    plane: &PlaneEvaluation,
    t: T,
) -> Result<IntersectionPoint<T>, CurveIntersectionError> {
    Ok(IntersectionPoint {
        point: curve.evaluate(t),
        t1: t,
        t2: None,
        intersection_type: if plane.transverse(curve.derivative(t))? {
            IntersectionType::Transversal
        } else {
            IntersectionType::Tangent
        },
    })
}
