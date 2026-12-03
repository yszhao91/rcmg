//! 周期解析曲面上的圆等参 p-curve。

use rcmg_topo::{CurveGeometry, ParametricCurve2D};

use crate::{
    ExactAnalyticSurface, IntersectionMaterializeOptions,
    exact_intersection_trim::FaceParameterization,
    exact_numeric_tolerance::certified_projection_residual_limit,
    exact_parameter_geometry::unwrap_periodic_near,
};

/// 把位于周期解析曲面上的圆弧识别为仿射 U、V 参数线。
///
/// 对同原生角度/振荡系数且中心平移获Within证书的圆拉伸，直接保持u=t；裁剪角域
/// 只限制查询覆盖，不参与支撑系数身份。其它解析族仍保原周期连续投影及九样本路径；
/// 其原失败回退不因本入口变化，不把样本相似冒充新的系数证明。
pub(super) fn project_isoparametric_circle(
    curve: &CurveGeometry,
    range: (f32, f32),
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Option<ParametricCurve2D> {
    let circular_extrusion = surface.curve_extrusion_profile().is_some_and(is_circle);
    let periodic_analytic = matches!(
        surface.analytic_support(),
        Some(
            ExactAnalyticSurface::Cylinder(_)
                | ExactAnalyticSurface::Cone(_)
                | ExactAnalyticSurface::Sphere(_)
                | ExactAnalyticSurface::Torus(_)
        )
    );
    if !is_circle(curve) || (!circular_extrusion && !periodic_analytic) {
        return None;
    }
    let span = range.1 - range.0;
    let period = surface.u_period();
    if !span.is_finite()
        || span.abs() <= f32::EPSILON
        || !period.is_finite()
        || period <= 0.0
        || span.abs() > period + options.parameter_tolerance
    {
        return None;
    }

    // 保留原范围/周期准入。真同支撑圆优先复用完整系数关系，不能以atan2端点重新拟合u。
    if let Some(exact) = exact_extrusion_circle(curve, range, surface, options.surface_tolerance) {
        return Some(exact);
    }

    let parameters = (0..=8)
        .map(|index| range.0 + span * index as f32 / 8.0)
        .collect::<alloc::vec::Vec<_>>();
    let mut projected = alloc::vec::Vec::<[f32; 2]>::with_capacity(parameters.len());
    for parameter in parameters.iter().copied() {
        let point = rcmg_topo::evaluate_curve(curve, parameter);
        let mut uv = surface
            .project(
                point,
                crate::exact_numeric_tolerance::certified_surface_projection_tolerance(
                    point,
                    options.surface_tolerance,
                ),
            )
            .ok()?;
        if let Some(previous) = projected.last() {
            uv[0] = unwrap_periodic_near(uv[0], previous[0], period);
        }
        projected.push(uv);
    }

    let start = projected[0];
    let end = projected[projected.len() - 1];
    let inverse_span = 1.0 / span;
    let direction = [
        (end[0] - start[0]) * inverse_span,
        (end[1] - start[1]) * inverse_span,
    ];
    if direction.into_iter().any(|value| !value.is_finite())
        || (direction[0].abs() - 1.0).abs() > options.parameter_tolerance * 8.0
    {
        return None;
    }
    let origin = [
        start[0] - direction[0] * range.0,
        start[1] - direction[1] * range.0,
    ];

    for (parameter, measured_uv) in parameters.into_iter().zip(projected) {
        let expected_uv = [
            origin[0] + direction[0] * parameter,
            origin[1] + direction[1] * parameter,
        ];
        let parameter_residual =
            (expected_uv[0] - measured_uv[0]).hypot(expected_uv[1] - measured_uv[1]);
        if parameter_residual > options.parameter_tolerance * 8.0 {
            return None;
        }
        let point = rcmg_topo::evaluate_curve(curve, parameter);
        let evaluated = surface.evaluate(expected_uv);
        if (evaluated - point).length()
            > certified_projection_residual_limit(point, evaluated, options.surface_tolerance)
        {
            return None;
        }
    }
    Some(ParametricCurve2D::Line { origin, direction })
}

/// 同一CircularArc支撑仅平移中心时，整个参数区间的u恒等，不靠有限采样判同。
/// 其它相位/轴/半径仍走原一般投影；合法trim可不同，但实际参数须获两个声明的覆盖。
pub(crate) fn exact_extrusion_circle(
    curve: &CurveGeometry,
    range: (f32, f32),
    surface: FaceParameterization<'_>,
    tolerance: f32,
) -> Option<ParametricCurve2D> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        start_angle,
        end_angle,
    } = curve
    else {
        return None;
    };
    let CurveGeometry::CircularArc {
        center: base,
        normal: n,
        reference_direction: x,
        radius: r,
        start_angle: a,
        end_angle: b,
    } = surface.curve_extrusion_profile()?
    else {
        return None;
    };
    if normal != n
        || reference_direction != x
        || radius != r
        || !covers((*start_angle, *end_angle), range)
        || !covers((*a, *b), range)
    {
        return None;
    }
    if !tolerance.is_finite()
        || tolerance <= 0.
        || !radius.is_finite()
        || *radius <= tolerance
        || !start_angle.is_finite()
        || !end_angle.is_finite()
        || rcmg_topo::tessellation::try_circular_arc_axes(*normal, *reference_direction).is_none()
    {
        return None;
    }
    let direction = surface.curve_extrusion_direction()?;
    let wide = |p: rcmg_core::XYZ<f32>| {
        rcmg_core::XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z))
    };
    let d = wide(direction);
    let denominator = d.dot(d);
    if !denominator.is_finite() || denominator <= 0. {
        return None;
    }
    let v = (wide(*center) - wide(*base)).dot(d) / denominator;
    let v = v as f32;
    if !v.is_finite() {
        return None;
    }
    // 常量平移须约束实数系数，不以f32重建相等冒充整段残差为零。
    use rcmg_geometry::point_distance::{
        PointDistanceRelation, classify_interval_point_distance, plane_point_interval_f32,
    };
    use rcmg_scalar::Interval64;
    let reconstructed = plane_point_interval_f32(
        *base,
        direction,
        rcmg_core::XYZ::ZERO,
        [
            Interval64::point(f64::from(v)).ok()?,
            Interval64::point(0.).ok()?,
        ],
    )
    .ok()?;
    if !matches!(
        classify_interval_point_distance(reconstructed, *center, tolerance),
        Ok(PointDistanceRelation::Within)
    ) {
        return None;
    }
    // 同一法向/reference/radius及原角参数使振荡系数完全一致；仅余已证常量中心平移。
    Some(ParametricCurve2D::Line {
        origin: [0., v],
        direction: [1., 0.],
    })
}

/// 已存储原生参数逐值包含；不wrap、钳位或扩大声明域。
fn covers(declared: (f32, f32), range: (f32, f32)) -> bool {
    [declared.0, declared.1, range.0, range.1]
        .into_iter()
        .all(f32::is_finite)
        && declared.0 < declared.1
        && declared.0 <= range.0.min(range.1)
        && range.0.max(range.1) <= declared.1
}

fn is_circle(curve: &CurveGeometry) -> bool {
    matches!(
        curve,
        CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. }
    )
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod translation;
