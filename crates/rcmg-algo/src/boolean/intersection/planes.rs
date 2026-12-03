use super::{FaceIntersection, IntersectionCurve};
use crate::boolean::BooleanError;
use rcmg_core::FloatScalar;
use rcmg_geometry::{
    Plane,
    intersection::{PlanePlaneError, PlanePlaneRelation, plane_plane_checked},
};

/// 两个无限支撑平面的交线；保留旧Option入口，平行/重合/错误返回None。
/// 唯一直线返回 `IntersectionCurve::Line`，不再创造任意长度的线段。
pub fn intersect_planes<T: FloatScalar>(
    first: &Plane<T>,
    second: &Plane<T>,
) -> Option<IntersectionCurve<T>> {
    match plane_plane_checked(first, second, T::from_f32(1e-6), T::from_f32(1e-6)) {
        Ok(PlanePlaneRelation::Line(line)) => Some(IntersectionCurve::Line(line)),
        _ => None,
    }
}

/// 旧命名保留的无限支撑平面适配，输入没有有限面边界，不能执行裁剪。
///
/// 横截返回无限Line，分离返回空。共面交集是二维区域，当前FaceIntersection
/// 的曲线/点结构不能表达，因此明确报IntersectionFailed，不谎称无交。
pub fn intersect_faces<T: FloatScalar>(
    first: &Plane<T>,
    second: &Plane<T>,
) -> Result<FaceIntersection<T>, BooleanError> {
    let relation = plane_plane_checked(first, second, T::from_f32(1e-6), T::from_f32(1e-6))
        .map_err(|error| match error {
            PlanePlaneError::NonFiniteResult => BooleanError::NumericalError,
            _ => BooleanError::InvalidGeometry,
        })?;
    match relation {
        PlanePlaneRelation::Line(line) => Ok(FaceIntersection {
            curves: alloc::vec![IntersectionCurve::Line(line)],
            points: alloc::vec![],
        }),
        PlanePlaneRelation::Parallel => Ok(FaceIntersection::empty()),
        PlanePlaneRelation::Coincident => Err(BooleanError::IntersectionFailed),
    }
}
