//! 种子对已有连续交线的覆盖判定；边界与投影均复用原Owner，不能把稀疏样点当曲线。
use crate::ExactIntersectionSpline3;
use crate::constraints::ParametricCurve;
use rcmg_core::XYZ;
use rcmg_curve::{CubicBezier, Curve, interpolation::bezier_cubic};

pub(super) fn point_near_curve(
    point: XYZ<f32>,
    curve: &ExactIntersectionSpline3,
    tolerance: f32,
) -> bool {
    let wide = |p: XYZ<f32>| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
    let target = wide(point);
    let tolerance = f64::from(tolerance);
    curve.segments().iter().any(|controls| {
        let cubic = CubicBezier::new(controls[0], controls[1], controls[2], controls[3]);
        let Some((minimum, maximum)) = cubic.conservative_bounds((0.0, 1.0)) else {
            // 没有界不能认证覆盖；保留该种子进入正常追踪，不把未知当已覆盖。
            return false;
        };
        if target.x < minimum.x - tolerance
            || target.x > maximum.x + tolerance
            || target.y < minimum.y - tolerance
            || target.y > maximum.y + tolerance
            || target.z < minimum.z - tolerance
            || target.z > maximum.z + tolerance
        {
            return false;
        }
        // 原ParametricCurve最近参数核仍归CAD，后续随完整曲线下沉；此处只做表示适配。
        // 仅包围界命中的四控制点进入原表示，不复制投影算法或维护另一份曲线缓存。
        let segment = ParametricCurve::Bezier {
            control_points: controls.to_vec(),
        };
        let parameter = segment.nearest_parameter(point);
        let [a, b, c, d] = (*controls).map(wide);
        // f32存储控制点可以精确提升到f64；用原通用Bezier核复核实际几何见证，
        // 避免世界坐标加权的f32舍入把接近但在容差外的曲线误判为覆盖。
        let witness = bezier_cubic(a, b, c, d, f64::from(parameter));
        (witness - target).length() <= tolerance
    })
}

#[cfg(test)]
#[path = "coverage/tests.rs"]
mod tests;
