//! 原平面与拉伸面路径；本片只机械迁出，平行平面的采样根搜索仍单列开放。
use super::projected_spline;
use crate::exact_face_support_intersection::SupportIntersection;
use crate::{ExactFacePairRelation, ExactIntersectionCurve3, ExactIntersectionSpline3, ExactLine};
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, evaluate_curve};
pub(super) fn intersect_plane_extrusion(
    plane: rcmg_surface::PlaneSurface<f32>,
    profile: &CurveGeometry,
    direction: XYZ<f32>,
    tolerance: f32,
) -> Option<SupportIntersection> {
    let raw_normal = plane.u_axis.cross(plane.v_axis);
    let normal_length = raw_normal.length();
    let direction_length = direction.length();
    if normal_length <= tolerance || direction_length <= tolerance {
        return None;
    }
    let normal = raw_normal / normal_length;
    let denominator = normal.dot(direction);
    if denominator.abs() <= 1.0e-5 * direction_length {
        return intersect_parallel_plane_extrusion(plane, profile, direction, normal, tolerance);
    }
    let range = crate::exact_curve_extrusion_parameter::parameter_range(profile)?;
    let project =
        |point: XYZ<f32>| point + direction * (normal.dot(plane.origin - point) / denominator);
    let breakpoints = crate::exact_bounded_scalar_roots::curve_breakpoints(profile).ok()?;
    let coordinate_scale = breakpoints
        .iter()
        .map(|parameter| project(evaluate_curve(profile, *parameter)).length())
        .fold(
            plane.origin.length().max(direction.length()).max(1.0),
            f32::max,
        );
    // 交线生产者只消耗一半表面容差，为后续投影与裁剪保留独立数值预算。
    let approximation_tolerance = (tolerance * 0.5).max(f32::EPSILON * coordinate_scale * 16.0);
    let Some(segments) = projected_spline::project_segments(
        profile,
        range,
        &breakpoints,
        project,
        approximation_tolerance,
    ) else {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!(
                "RCMG transverse plane/extrusion projection failed: profile={:?}, range={range:?}, spans={}, approximation_tolerance={approximation_tolerance:?}, nurbs={:?}",
                crate::exact_brep_diagnostics::curve_kind(profile),
                breakpoints.len() - 1,
                match profile {
                    CurveGeometry::Nurbs(curve) => Some((
                        curve.degree(),
                        curve.control_points().len(),
                        curve.knots().len()
                    )),
                    _ => None,
                },
            );
        }
        return None;
    };
    let spline =
        ExactIntersectionSpline3::new(segments, false, approximation_tolerance.max(1.0e-7)).ok()?;
    Some(SupportIntersection {
        relation: ExactFacePairRelation::Transverse,
        curves: alloc::vec![ExactIntersectionCurve3::Spline(spline)],
        contact_points: alloc::vec::Vec::new(),
    })
}

fn intersect_parallel_plane_extrusion(
    plane: rcmg_surface::PlaneSurface<f32>,
    profile: &CurveGeometry,
    direction: XYZ<f32>,
    normal: XYZ<f32>,
    tolerance: f32,
) -> Option<SupportIntersection> {
    const MAX_SAMPLE_INTERVALS: usize = 8_192;
    let parameters =
        match crate::exact_bounded_scalar_roots::curve_parameters(profile, MAX_SAMPLE_INTERVALS) {
            Ok(parameters) => parameters,
            Err(()) => {
                trace_parallel_plane_failure("sampling-budget", profile, None);
                return None;
            }
        };
    let coordinate_scale = parameters
        .iter()
        .step_by((parameters.len() / 32).max(1))
        .map(|parameter| evaluate_curve(profile, *parameter).length())
        .fold(
            plane.origin.length().max(direction.length()).max(1.0),
            f32::max,
        );
    let value_tolerance = tolerance.max(f32::EPSILON * coordinate_scale * 64.0);
    let signed_distance =
        |parameter: f32| normal.dot(evaluate_curve(profile, parameter) - plane.origin);
    if profile_coplanar(profile, plane.origin, normal, value_tolerance) {
        return Some(SupportIntersection {
            relation: ExactFacePairRelation::Coincident,
            curves: alloc::vec::Vec::new(),
            contact_points: alloc::vec::Vec::new(),
        });
    }
    let Some(range) = crate::exact_curve_extrusion_parameter::parameter_range(profile) else {
        trace_parallel_plane_failure("parameter-range", profile, Some(parameters.len()));
        return None;
    };
    let parameter_tolerance = f32::EPSILON * range.0.abs().max(range.1.abs()).max(1.0) * 32.0;
    let roots = match crate::exact_bounded_scalar_roots::isolate_roots(
        &parameters,
        signed_distance,
        value_tolerance,
        parameter_tolerance,
        64,
    ) {
        Ok(roots) => roots,
        Err(()) => {
            trace_parallel_plane_failure("root-isolation", profile, Some(parameters.len()));
            return None;
        }
    };
    let axis = direction / direction.length();
    let mut curves = alloc::vec::Vec::with_capacity(roots.len());
    let mut all_tangent = !roots.is_empty();
    for parameter in roots {
        let point = evaluate_curve(profile, parameter);
        let origin = point - axis * point.dot(axis);
        if curves.iter().any(|curve| match curve {
            ExactIntersectionCurve3::Line(line) => {
                (line.origin - origin).length() <= value_tolerance
            }
            _ => false,
        }) {
            continue;
        }
        let derivative =
            projected_spline::projected_derivative(profile, range, parameter, |point| point);
        all_tangent &= normal.dot(derivative).abs() <= value_tolerance * 4.0;
        curves.push(ExactIntersectionCurve3::Line(ExactLine {
            origin,
            direction: axis,
        }));
    }
    Some(SupportIntersection {
        relation: if curves.is_empty() {
            ExactFacePairRelation::Disjoint
        } else if all_tangent {
            ExactFacePairRelation::Tangent
        } else {
            ExactFacePairRelation::Transverse
        },
        curves,
        contact_points: alloc::vec::Vec::new(),
    })
}

fn trace_parallel_plane_failure(rule: &str, profile: &CurveGeometry, sample_count: Option<usize>) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG parallel plane/extrusion failed: rule={rule}, profile={:?}, range={:?}, samples={sample_count:?}",
            crate::exact_brep_diagnostics::curve_kind(profile),
            crate::exact_curve_extrusion_parameter::parameter_range(profile),
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (rule, profile, sample_count);
}

fn profile_coplanar(
    profile: &CurveGeometry,
    plane_origin: XYZ<f32>,
    plane_normal: XYZ<f32>,
    tolerance: f32,
) -> bool {
    let on_plane = |point: XYZ<f32>| plane_normal.dot(point - plane_origin).abs() <= tolerance;
    match profile {
        CurveGeometry::Nurbs(curve) => curve.control_points().iter().copied().all(on_plane),
        CurveGeometry::Line { start, end } => on_plane(*start) && on_plane(*end),
        CurveGeometry::Arc { center, radius, .. } => {
            on_plane(*center)
                && plane_normal.x.abs() * *radius <= tolerance
                && plane_normal.y.abs() * *radius <= tolerance
        }
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            ..
        } => {
            let axis_length = normal.length();
            let reference_length = reference_direction.length();
            if axis_length <= tolerance || reference_length <= tolerance {
                return false;
            }
            let x = *reference_direction / reference_length;
            let y = (*normal / axis_length).cross(x);
            on_plane(*center)
                && plane_normal.dot(x).abs() * *radius <= tolerance
                && plane_normal.dot(y).abs() * *radius <= tolerance
        }
        CurveGeometry::SweepRail { .. } | CurveGeometry::LoftRail { .. } => false,
    }
}
