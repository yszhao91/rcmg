//! 原解析曲线的常量成本保守范围；不采样、不声称裁剪弧最紧界。
use crate::CurveGeometry;
use rcmg_core::XYZ;
use rcmg_scalar::Interval64 as Interval;

/// 包含Line裁剪段或CircularArc整圆的轴对齐范围。
/// 圆复用原求值坐标架，以sin/cos∈[-1,1]的系数包络覆盖任意方向/周期/裁剪；
/// 整圆数学曲线与原f32逐步乘加都被包含，后者以有限三角函数值在[-1,1]为前提。
/// 该接口不认证三角函数误差或真圆坐标架精度；溢出/未知家族返回None。
pub fn analytic_curve_bounds(
    curve: &CurveGeometry,
    range: (f32, f32),
) -> Option<(XYZ<f32>, XYZ<f32>)> {
    if ![range.0, range.1].into_iter().all(f32::is_finite) || range.0 == range.1 {
        return None;
    }
    let bounds: [Interval; 3] = match curve {
        CurveGeometry::Line { start, end } => {
            if !finite(*start) || !finite(*end) {
                return None;
            }
            let t = Interval::new(
                f64::from(range.0.min(range.1)),
                f64::from(range.0.max(range.1)),
            )
            .ok()?;
            let a = [start.x, start.y, start.z];
            let b = [end.x, end.y, end.z];
            let coordinate = |i| {
                let d = rounded(point(b[i])?.sub_outward(point(a[i])?))?;
                rounded(point(a[i])?.add_outward(rounded(d.mul_outward(t))?))
            };
            [coordinate(0)?, coordinate(1)?, coordinate(2)?]
        }
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => {
            if !finite(*center)
                || !finite(*normal)
                || !finite(*reference_direction)
                || !radius.is_finite()
                || *radius <= 0.
                || !start_angle.is_finite()
                || !end_angle.is_finite()
            {
                return None;
            }
            let (x, y) = super::curve::try_circular_arc_axes(*normal, *reference_direction)?;
            if !finite(x) || !finite(y) || x == XYZ::new(0., 0., 0.) || y == XYZ::new(0., 0., 0.) {
                return None;
            }
            let radial = rounded(point(*radius)?.mul_outward(Interval::new(-1., 1.).ok()?))?;
            let c = [center.x, center.y, center.z];
            let u = [x.x, x.y, x.z];
            let v = [y.x, y.y, y.z];
            let coordinate = |i| {
                let first = rounded(point(u[i])?.mul_outward(radial))?;
                let last = rounded(point(v[i])?.mul_outward(radial))?;
                rounded(rounded(point(c[i])?.add_outward(first))?.add_outward(last))
            };
            [coordinate(0)?, coordinate(1)?, coordinate(2)?]
        }
        _ => return None,
    };
    Some((
        XYZ::new(
            bounds[0].lower() as f32,
            bounds[1].lower() as f32,
            bounds[2].lower() as f32,
        ),
        XYZ::new(
            bounds[0].upper() as f32,
            bounds[1].upper() as f32,
            bounds[2].upper() as f32,
        ),
    ))
}
fn point(value: f32) -> Option<Interval> {
    Interval::point(f64::from(value)).ok()
}
fn finite(p: XYZ<f32>) -> bool {
    [p.x, p.y, p.z].into_iter().all(f32::is_finite)
}
/// 单次原f32算术的单调舍入包络，同时包含未舍入实数；不追加任意世界epsilon。
fn rounded(value: Interval) -> Option<Interval> {
    let low = (value.lower() as f32).next_down();
    let high = (value.upper() as f32).next_up();
    if !low.is_finite() || !high.is_finite() {
        return None;
    }
    Interval::new(f64::from(low), f64::from(high)).ok()
}

#[cfg(test)]
mod tests;
