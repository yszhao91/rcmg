//! 解析交线到权威 B-Rep 三维曲线的精确转换。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::CurveGeometry;

use crate::{ExactEllipse3, ExactIntersectionCurve3, IntersectionMaterializeError};
#[cfg(test)]
#[path = "exact_intersection_curve_brep/tests.rs"]
mod tests;

pub(crate) fn brep_curve(
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
) -> Result<(CurveGeometry, (f32, f32)), IntersectionMaterializeError> {
    match curve {
        ExactIntersectionCurve3::Line(line) => {
            // 解析直线保持原类型；端点重参到[0,1]与旧一次同权NURBS完全同参数，
            // 不把任意样条用端点拟合成线，也不让直接作者错误拒绝合法贯穿交线。
            if !range.0.is_finite() || !range.1.is_finite() || range.0 == range.1 {
                return Err(IntersectionMaterializeError::CurveConversion);
            }
            Ok((
                CurveGeometry::Line {
                    start: line.point_at(range.0),
                    end: line.point_at(range.1),
                },
                (0.0, 1.0),
            ))
        }
        ExactIntersectionCurve3::Circle(circle) => {
            if !range.0.is_finite() || !range.1.is_finite() || range.0 == range.1 {
                return Err(IntersectionMaterializeError::CurveConversion);
            }
            // B-Rep 参数范围统一保持递增。下降圆弧通过反转法向和参数符号保持
            // 起终点及几何轨迹不变，而不是把反向语义泄漏给所有拓扑消费者。
            let (normal, parameter_range) = if range.1 > range.0 {
                (circle.normal, range)
            } else {
                (-circle.normal, (-range.0, -range.1))
            };
            let reference = circle_frame(crate::ExactCircle3 { normal, ..*circle });
            Ok((
                CurveGeometry::CircularArc {
                    center: circle.center,
                    normal,
                    reference_direction: reference,
                    radius: circle.radius,
                    start_angle: parameter_range.0,
                    end_angle: parameter_range.1,
                },
                parameter_range,
            ))
        }
        ExactIntersectionCurve3::Ellipse(ellipse) => ellipse_nurbs(*ellipse, range),
        ExactIntersectionCurve3::Spline(spline) => spline_nurbs(spline, range),
    }
}

fn spline_nurbs(
    spline: &crate::ExactIntersectionSpline3,
    range: (f32, f32),
) -> Result<(CurveGeometry, (f32, f32)), IntersectionMaterializeError> {
    let native = spline.parameter_range();
    if !range.0.is_finite()
        || !range.1.is_finite()
        || range.0 < native.0
        || range.1 > native.1
        || range.1 <= range.0
    {
        return Err(IntersectionMaterializeError::CurveConversion);
    }
    let segments = spline.segments();
    let mut controls = Vec::with_capacity(segments.len() * 3 + 1);
    controls.extend_from_slice(&segments[0]);
    for segment in &segments[1..] {
        controls.extend_from_slice(&segment[1..]);
    }
    let mut knots = Vec::with_capacity(controls.len() + 4);
    knots.extend([0.0; 4]);
    for index in 1..segments.len() {
        knots.extend([index as f32; 3]);
    }
    knots.extend([segments.len() as f32; 4]);
    let weights = alloc::vec![1.0; controls.len()];
    Ok((
        CurveGeometry::Nurbs(NurbsCurve::new(controls, weights, knots, 3)),
        range,
    ))
}

fn ellipse_nurbs(
    ellipse: ExactEllipse3,
    range: (f32, f32),
) -> Result<(CurveGeometry, (f32, f32)), IntersectionMaterializeError> {
    let span = range.1 - range.0;
    let segment_count = (span.abs() / core::f32::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let step = span / segment_count as f32;
    let mut controls = Vec::with_capacity(segment_count * 2 + 1);
    let mut weights = Vec::with_capacity(segment_count * 2 + 1);
    let mut knots = Vec::with_capacity(segment_count * 2 + 4);
    knots.extend([0.0; 3]);
    controls.push(ellipse_point(ellipse, range.0));
    weights.push(1.0);
    for index in 0..segment_count {
        let start = range.0 + step * index as f32;
        let end = start + step;
        let middle = (start + end) * 0.5;
        let weight = (step * 0.5).cos();
        if weight.abs() <= 1.0e-8 {
            return Err(IntersectionMaterializeError::CurveConversion);
        }
        controls.push(
            ellipse.center
                + ellipse.axis_u * (middle.cos() / weight)
                + ellipse.axis_v * (middle.sin() / weight),
        );
        weights.push(weight);
        controls.push(ellipse_point(ellipse, end));
        weights.push(1.0);
        if index + 1 < segment_count {
            let knot = (index + 1) as f32;
            knots.extend([knot, knot]);
        }
    }
    knots.extend([segment_count as f32; 3]);
    Ok((
        CurveGeometry::Nurbs(NurbsCurve::new(controls, weights, knots, 2)),
        (0.0, segment_count as f32),
    ))
}

fn ellipse_point(ellipse: ExactEllipse3, parameter: f32) -> XYZ<f32> {
    ellipse.center + ellipse.axis_u * parameter.cos() + ellipse.axis_v * parameter.sin()
}

fn circle_frame(circle: crate::ExactCircle3) -> XYZ<f32> {
    let reference = if circle.normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    (reference - circle.normal * reference.dot(circle.normal)).normalize()
}
