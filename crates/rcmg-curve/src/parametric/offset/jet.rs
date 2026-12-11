//! 复用原Curve Jet、Core范数与OffsetDirection唯一法向，不再用3D速度缩短XY位移。
use crate::{
    OffsetDirection, OffsetError, ParametricCurve, offset::normal_from_unit_tangent,
    scalar::is_finite,
};
use rcmg_core::{FloatScalar, XYZ, reduction::norm};
fn finite<T: FloatScalar>(p: XYZ<T>) -> bool {
    [p.x, p.y, p.z].into_iter().all(is_finite)
}
pub(super) fn offset_jet<T: FloatScalar>(
    curve: &ParametricCurve<T>,
    parameter: T,
    distance: T,
) -> Result<(XYZ<T>, XYZ<T>), OffsetError> {
    let jet = curve.jet(parameter);
    // 显式圆弧端点按原point_at保真；内侧Jet导数仍沿原曲线合同，不改作者端点。
    let source_point = if matches!(curve, ParametricCurve::CircularArc { .. }) {
        curve.point_at(parameter)
    } else {
        jet.point
    };
    if !finite(source_point) || !finite(jet.first) {
        return Err(OffsetError::InvalidSample);
    }
    if distance == T::ZERO {
        return Ok((source_point, jet.first));
    }
    if !finite(jet.second) {
        return Err(OffsetError::InvalidSample);
    }
    if jet.first == XYZ::ZERO {
        return Err(OffsetError::InvalidSample);
    }
    // 此入口固定参考Z；先取XY方向，避免大Z归一化先吞掉合法的微小XY分量。
    let xy_speed = norm([jet.first.x, jet.first.y].into_iter());
    if !is_finite(xy_speed) || xy_speed <= T::ZERO {
        return Err(OffsetError::InvalidDirection);
    }
    let tangent = XYZ::new(jet.first.x / xy_speed, jet.first.y / xy_speed, T::ZERO);
    let normal = normal_from_unit_tangent(OffsetDirection::CrossTangent(XYZ::Z), tangent)?;
    // n'=投影到n正交空间的(Z×P'')/|Z×P'|；先除速度，避免先乘平方范数。
    let raw_derivative = XYZ::new(-jet.second.y, jet.second.x, T::ZERO) / xy_speed;
    let normal_derivative = raw_derivative - normal * normal.dot(raw_derivative);
    let point = source_point + normal * distance;
    let first = jet.first + normal_derivative * distance;
    if !finite(point) || !finite(first) {
        return Err(OffsetError::NumericRange);
    }
    if point == source_point {
        return Err(OffsetError::NumericResolution);
    }
    Ok((point, first))
}
