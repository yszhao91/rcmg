//! 常用二维解析曲线对的闭式交点。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::{CurveIntersection, ParametricCurve};

mod shared_endpoint;

/// 返回 `Some` 表示该曲线组合已由解析分派完整处理。
pub(super) fn intersections(
    first: &ParametricCurve,
    second: &ParametricCurve,
    tolerance: f32,
) -> Option<Vec<CurveIntersection>> {
    match (first, second) {
        (
            ParametricCurve::Line { start: a, end: b },
            ParametricCurve::Line { start: c, end: d },
        ) => Some(line_line(*a, *b, *c, *d, tolerance)),
        (ParametricCurve::Line { start, end }, curve) if circle(curve).is_some() => {
            Some(line_circle(*start, *end, curve, tolerance))
        }
        (curve, ParametricCurve::Line { start, end }) if circle(curve).is_some() => {
            Some(swapped(line_circle(*start, *end, curve, tolerance)))
        }
        (first, second) if circle(first).is_some() && circle(second).is_some() => {
            Some(circle_circle(first, second, tolerance))
        }
        (ParametricCurve::Line { start, end }, curve) if ellipse(curve).is_some() => {
            Some(line_ellipse(*start, *end, curve, tolerance))
        }
        (curve, ParametricCurve::Line { start, end }) if ellipse(curve).is_some() => {
            Some(swapped(line_ellipse(*start, *end, curve, tolerance)))
        }
        _ => None,
    }
}

fn line_line(
    a: XYZ<f32>,
    b: XYZ<f32>,
    c: XYZ<f32>,
    d: XYZ<f32>,
    tolerance: f32,
) -> Vec<CurveIntersection> {
    let first = b - a;
    let second = d - c;
    let denominator = cross(first, second);
    if denominator.abs() <= tolerance * first.length().max(second.length()).max(1.0) {
        return Vec::new();
    }
    // 精确共享原端点只消费公共证书，避免求交舍入制造近端微边。
    if denominator.is_finite()
        && let Some(hit) = shared_endpoint::intersection(a, b, c, d)
    {
        return vec![hit];
    }
    let offset = c - a;
    let ta = cross(offset, second) / denominator;
    let tb = cross(offset, first) / denominator;
    if !in_unit_domain(ta, tolerance, first.length())
        || !in_unit_domain(tb, tolerance, second.length())
    {
        return Vec::new();
    }
    vec![CurveIntersection {
        point: a + first * ta,
        parameter_a: ta.clamp(0.0, 1.0),
        parameter_b: tb.clamp(0.0, 1.0),
        tangent: false,
    }]
}

fn line_circle(
    start: XYZ<f32>,
    end: XYZ<f32>,
    curve: &ParametricCurve,
    tolerance: f32,
) -> Vec<CurveIntersection> {
    let (center, radius) = circle(curve).expect("解析分派已确认圆曲线");
    let direction = end - start;
    let relative = start - center;
    let a = dot2(direction, direction);
    let b = 2.0 * dot2(relative, direction);
    let c = dot2(relative, relative) - radius * radius;
    roots(a, b, c, tolerance)
        .into_iter()
        .filter_map(|line_parameter| {
            if !in_unit_domain(line_parameter, tolerance, direction.length()) {
                return None;
            }
            let point = start + direction * line_parameter;
            let curve_parameter = accepted_parameter(curve, point, tolerance)?;
            Some(CurveIntersection {
                point,
                parameter_a: line_parameter.clamp(0.0, 1.0),
                parameter_b: curve_parameter,
                tangent: (dot2(direction, point - center)).abs()
                    <= tolerance * direction.length().max(1.0) * radius.max(1.0),
            })
        })
        .collect()
}

fn circle_circle(
    first: &ParametricCurve,
    second: &ParametricCurve,
    tolerance: f32,
) -> Vec<CurveIntersection> {
    let (a, radius_a) = circle(first).expect("解析分派已确认第一条圆曲线");
    let (b, radius_b) = circle(second).expect("解析分派已确认第二条圆曲线");
    let delta = b - a;
    let distance = (delta.x * delta.x + delta.y * delta.y).sqrt();
    if distance <= tolerance
        || distance > radius_a + radius_b + tolerance
        || distance < (radius_a - radius_b).abs() - tolerance
    {
        return Vec::new();
    }
    let along =
        (radius_a * radius_a - radius_b * radius_b + distance * distance) / (2.0 * distance);
    let height_squared = (radius_a * radius_a - along * along).max(0.0);
    let height = height_squared.sqrt();
    let unit = XYZ::new(delta.x / distance, delta.y / distance, 0.0);
    let base = a + unit * along;
    let normal = XYZ::new(-unit.y, unit.x, 0.0);
    let count = if height <= tolerance { 1 } else { 2 };
    (0..count)
        .filter_map(|index| {
            let sign = if index == 0 { 1.0 } else { -1.0 };
            let point = base + normal * (height * sign);
            Some(CurveIntersection {
                point,
                parameter_a: accepted_parameter(first, point, tolerance)?,
                parameter_b: accepted_parameter(second, point, tolerance)?,
                tangent: height <= tolerance,
            })
        })
        .collect()
}

fn line_ellipse(
    start: XYZ<f32>,
    end: XYZ<f32>,
    curve: &ParametricCurve,
    tolerance: f32,
) -> Vec<CurveIntersection> {
    let (center, axis_u, axis_v) = ellipse(curve).expect("解析分派已确认椭圆曲线");
    let determinant = axis_u.x * axis_v.y - axis_u.y * axis_v.x;
    if determinant.abs() <= tolerance * tolerance {
        return Vec::new();
    }
    let local = |value: XYZ<f32>| {
        let offset = value - center;
        [
            (offset.x * axis_v.y - offset.y * axis_v.x) / determinant,
            (axis_u.x * offset.y - axis_u.y * offset.x) / determinant,
        ]
    };
    let origin = local(start);
    let target = local(end);
    let direction = [target[0] - origin[0], target[1] - origin[1]];
    let a = direction[0] * direction[0] + direction[1] * direction[1];
    let b = 2.0 * (origin[0] * direction[0] + origin[1] * direction[1]);
    let c = origin[0] * origin[0] + origin[1] * origin[1] - 1.0;
    let world_direction = end - start;
    roots(a, b, c, tolerance)
        .into_iter()
        .filter_map(|line_parameter| {
            if !in_unit_domain(line_parameter, tolerance, world_direction.length()) {
                return None;
            }
            let point = start + world_direction * line_parameter;
            Some(CurveIntersection {
                point,
                parameter_a: line_parameter.clamp(0.0, 1.0),
                parameter_b: accepted_parameter(curve, point, tolerance)?,
                tangent: (b * b - 4.0 * a * c).abs() <= tolerance * tolerance * 16.0,
            })
        })
        .collect()
}

fn circle(curve: &ParametricCurve) -> Option<(XYZ<f32>, f32)> {
    match curve {
        ParametricCurve::Circle { center, rim, .. } => Some((*center, (*rim - *center).length())),
        ParametricCurve::CircularArc { center, start, .. } => {
            Some((*center, (*start - *center).length()))
        }
        _ => None,
    }
}

fn ellipse(curve: &ParametricCurve) -> Option<(XYZ<f32>, XYZ<f32>, XYZ<f32>)> {
    match curve {
        ParametricCurve::Ellipse {
            center,
            major,
            minor,
        }
        | ParametricCurve::EllipticArc {
            center,
            major,
            minor,
            ..
        } => Some((*center, *major, *minor)),
        _ => None,
    }
}

fn accepted_parameter(curve: &ParametricCurve, point: XYZ<f32>, tolerance: f32) -> Option<f32> {
    let parameter = curve.nearest_parameter(point);
    ((curve.point_at(parameter) - point).length() <= tolerance * 4.0).then_some(parameter)
}

fn roots(a: f32, b: f32, c: f32, tolerance: f32) -> Vec<f32> {
    if a.abs() <= 1.0e-12 {
        return if b.abs() <= 1.0e-12 {
            Vec::new()
        } else {
            vec![-c / b]
        };
    }
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < -tolerance * tolerance {
        return Vec::new();
    }
    if discriminant.abs() <= tolerance * tolerance {
        return vec![-b / (2.0 * a)];
    }
    let root = discriminant.sqrt();
    vec![(-b - root) / (2.0 * a), (-b + root) / (2.0 * a)]
}

fn swapped(values: Vec<CurveIntersection>) -> Vec<CurveIntersection> {
    values
        .into_iter()
        .map(|value| CurveIntersection {
            parameter_a: value.parameter_b,
            parameter_b: value.parameter_a,
            ..value
        })
        .collect()
}

fn in_unit_domain(value: f32, tolerance: f32, length: f32) -> bool {
    let parameter_tolerance = tolerance / length.max(tolerance);
    (-parameter_tolerance..=1.0 + parameter_tolerance).contains(&value)
}
fn dot2(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y
}
fn cross(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.y - a.y * b.x
}
