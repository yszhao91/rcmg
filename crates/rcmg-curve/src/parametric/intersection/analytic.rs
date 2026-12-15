//! 常用二维解析曲线对只产生原双参数种子；最终点/接触分类由共同精化核负责。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::ParametricCurve;

/// Some只表示该曲线组合有解析候选公式，不证明数值域或覆盖完整。
pub(super) fn intersections(
    first: &ParametricCurve,
    second: &ParametricCurve,
    tolerance: f32,
) -> Result<Option<Vec<[f32; 2]>>, crate::CurveIntersectionError> {
    Ok(match (first, second) {
        (ParametricCurve::Line { start, end }, curve) if circle(curve).is_some() => {
            Some(line_circle(*start, *end, curve, tolerance)?)
        }
        (curve, ParametricCurve::Line { start, end }) if circle(curve).is_some() => {
            Some(swapped(line_circle(*start, *end, curve, tolerance)?))
        }
        (first, second) if circle(first).is_some() && circle(second).is_some() => {
            Some(circle_circle(first, second, tolerance)?)
        }
        (ParametricCurve::Line { start, end }, curve) if ellipse(curve).is_some() => {
            Some(line_ellipse(*start, *end, curve, tolerance))
        }
        (curve, ParametricCurve::Line { start, end }) if ellipse(curve).is_some() => {
            Some(swapped(line_ellipse(*start, *end, curve, tolerance)))
        }
        _ => None,
    })
}

fn line_circle(
    start: XYZ<f32>,
    end: XYZ<f32>,
    curve: &ParametricCurve,
    tolerance: f32,
) -> Result<Vec<[f32; 2]>, crate::CurveIntersectionError> {
    use rcmg_geometry::line_incidence::LineParameterDomain;
    Ok(super::round_line::query(
        curve,
        [[start.x, start.y], [end.x, end.y]],
        LineParameterDomain::Segment,
        tolerance,
    )?
    .intersections
    .into_iter()
    .filter_map(|hit| Some([hit.t2?, hit.t1]))
    .collect())
}

fn circle_circle(
    first: &ParametricCurve,
    second: &ParametricCurve,
    tolerance: f32,
) -> Result<Vec<[f32; 2]>, crate::CurveIntersectionError> {
    use crate::CurveIntersectionError as Error;
    for curve in [first, second] {
        if let ParametricCurve::CircularArc { start, .. } = curve {
            curve
                .project_circular_arc(*start)
                .map_err(|_| Error::InvalidInput)?;
        }
    }
    let (a, ra) = circle(first).ok_or(Error::InvalidInput)?;
    let (b, rb) = circle(second).ok_or(Error::InvalidInput)?;
    let dx = f64::from(b.x) - f64::from(a.x);
    let dy = f64::from(b.y) - f64::from(a.y);
    let d = dx.hypot(dy);
    let tol = f64::from(tolerance);
    let (sum, diff) = (ra + rb, ra - rb);
    if d == 0. || d > sum + tol || d < diff.abs() - tol {
        return Ok(Vec::new());
    }
    // 公共弦高用海伦公式的四个线性因子。接近内切或外切时保留小量，单位 m。
    let along = (diff * sum + d * d) / (2. * d);
    let height = ((sum - d) * (sum + d) * (d - diff) * (d + diff))
        .max(0.)
        .sqrt()
        / (2. * d);
    let (ux, uy) = (dx / d, dy / d);
    let mut hits = Vec::with_capacity(2);
    for offset in [height, -height]
        .into_iter()
        .take(if height == 0. { 1 } else { 2 })
    {
        let x = (f64::from(a.x) + ux * along - uy * offset) as f32;
        let y = (f64::from(a.y) + uy * along + ux * offset) as f32;
        if !x.is_finite() || !y.is_finite() {
            return Err(Error::NumericalRange);
        }
        let point = XYZ::new(x, y, 0.);
        if let (Some(u), Some(v)) = (
            accepted_parameter(first, point, tolerance),
            accepted_parameter(second, point, tolerance),
        ) {
            hits.push([u, v]);
        }
    }
    Ok(hits)
}

fn line_ellipse(
    start: XYZ<f32>,
    end: XYZ<f32>,
    curve: &ParametricCurve,
    tolerance: f32,
) -> Vec<[f32; 2]> {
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
            Some([
                line_parameter.clamp(0.0, 1.0),
                accepted_parameter(curve, point, tolerance)?,
            ])
        })
        .collect()
}

pub(super) fn circle(curve: &ParametricCurve) -> Option<(XYZ<f32>, f64)> {
    let radius = |center: &XYZ<f32>, rim: &XYZ<f32>| {
        (f64::from(rim.x) - f64::from(center.x)).hypot(f64::from(rim.y) - f64::from(center.y))
    };
    match curve {
        ParametricCurve::Circle {
            center,
            rim,
            normal,
        } if normal.x == 0. && normal.y == 0. && rim.z == center.z => {
            Some((*center, radius(center, rim)))
        }
        ParametricCurve::CircularArc {
            center,
            start,
            end,
            normal,
            ..
        } if normal.x == 0. && normal.y == 0. && start.z == center.z && end.z == center.z => {
            Some((*center, radius(center, start)))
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
        } if major.z == 0. && minor.z == 0. => Some((*center, *major, *minor)),
        _ => None,
    }
}

fn accepted_parameter(curve: &ParametricCurve, point: XYZ<f32>, tolerance: f32) -> Option<f32> {
    // 已确认XY支持面的解析分派；原Z仅验证有限，不能把投影求交当3D距离。
    let point = XYZ::new(point.x, point.y, curve.point_at(curve.domain().0).z);
    let parameter = match curve {
        ParametricCurve::CircularArc { .. } => curve.project_circular_arc(point).ok()?.parameter,
        _ => curve.nearest_parameter(point),
    };
    let delta = curve.point_at(parameter) - point;
    (rcmg_core::reduction::norm([delta.x, delta.y].into_iter()) <= tolerance * 4.0)
        .then_some(parameter)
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

fn swapped(values: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    values.into_iter().map(|[a, b]| [b, a]).collect()
}

fn in_unit_domain(value: f32, tolerance: f32, length: f32) -> bool {
    let parameter_tolerance = tolerance / length.max(tolerance);
    (-parameter_tolerance..=1.0 + parameter_tolerance).contains(&value)
}
