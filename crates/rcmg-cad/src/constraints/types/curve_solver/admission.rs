//! CAD优化器原尺度准入；数学结构由Curve校验一次。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

pub(super) fn accepts(curve: &ParametricCurve) -> bool {
    if !curve.is_valid() {
        return false;
    }
    match curve {
        ParametricCurve::Line { start, end } => (*end - *start).length() > 1.0e-6,
        ParametricCurve::Circle {
            center,
            rim,
            normal,
        } => normal.length() > 1.0e-6 && (*rim - *center).length() > 1.0e-6,
        ParametricCurve::CircularArc {
            center,
            start,
            end,
            normal,
            ..
        } => {
            normal.length() > 1.0e-6
                && (*start - *center).length() > 1.0e-6
                && (*end - *center).length() > 1.0e-6
                && (*end - *start).length() > 1.0e-6
        }
        ParametricCurve::Parabola {
            axis,
            lateral,
            min_parameter,
            max_parameter,
            ..
        } => axes(*axis, *lateral) && max_parameter - min_parameter > 1.0e-6,
        ParametricCurve::Hyperbola {
            major,
            minor,
            min_parameter,
            max_parameter,
            ..
        } => axes(*major, *minor) && max_parameter - min_parameter > 1.0e-6,
        ParametricCurve::Ellipse { major, minor, .. }
        | ParametricCurve::EllipticArc { major, minor, .. } => axes(*major, *minor),
        ParametricCurve::RationalQuadratic {
            start, end, weight, ..
        } => (*end - *start).length() > 1.0e-6 && weight.abs() > 1.0e-6,
        ParametricCurve::Bezier { .. } | ParametricCurve::BSpline { .. } => true,
    }
}
fn axes(first: XYZ<f32>, second: XYZ<f32>) -> bool {
    first.length() > 1.0e-6 && second.length() > 1.0e-6 && first.cross(second).length() > 1.0e-6
}
