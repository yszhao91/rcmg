//! 重合面边界的有限曲线等价、权威曲线与面域进入判定。

use super::*;

pub(super) fn face_has_equivalent_boundary(
    topology: &BRepTopology,
    boundary: &[EdgeId],
    source_curve: &CurveGeometry,
    source_range: (f32, f32),
    tolerance: f32,
) -> Result<bool, CoincidentFaceImprintError> {
    if boundary.iter().any(|edge_id| {
        let candidate = &topology.edges[edge_id.0];
        equivalent_finite_curves(
            source_curve,
            source_range,
            &candidate.curve,
            candidate.parameter_range,
            tolerance,
        ) || finite_line_contains(
            &candidate.curve,
            candidate.parameter_range,
            source_curve,
            source_range,
            tolerance,
        )
    }) {
        return Ok(true);
    }
    Ok(line_boundary_chain_covers(
        topology,
        boundary,
        source_curve,
        source_range,
        tolerance,
    ))
}

fn line_boundary_chain_covers(
    topology: &BRepTopology,
    boundary: &[EdgeId],
    source_curve: &CurveGeometry,
    source_range: (f32, f32),
    tolerance: f32,
) -> bool {
    if !matches!(source_curve, CurveGeometry::Line { .. }) {
        return false;
    }
    let start = rcmg_topo::evaluate_curve(source_curve, source_range.0);
    let end = rcmg_topo::evaluate_curve(source_curve, source_range.1);
    let direction = end - start;
    let length_squared = direction.dot(direction);
    if length_squared <= f32::MIN_POSITIVE {
        return false;
    }
    let mut intervals = boundary
        .iter()
        .filter_map(|edge_id| {
            let edge = &topology.edges[edge_id.0];
            if !matches!(edge.curve, CurveGeometry::Line { .. }) {
                return None;
            }
            let first = rcmg_topo::evaluate_curve(&edge.curve, edge.parameter_range.0);
            let second = rcmg_topo::evaluate_curve(&edge.curve, edge.parameter_range.1);
            let first_parameter = (first - start).dot(direction) / length_squared;
            let second_parameter = (second - start).dot(direction) / length_squared;
            let first_projection = start + direction * first_parameter;
            let second_projection = start + direction * second_parameter;
            if (first - first_projection).length() > tolerance
                || (second - second_projection).length() > tolerance
            {
                return None;
            }
            let minimum = first_parameter.min(second_parameter).max(0.0);
            let maximum = first_parameter.max(second_parameter).min(1.0);
            (maximum >= minimum).then_some((minimum, maximum))
        })
        .collect::<Vec<_>>();
    intervals.sort_by(|left, right| left.0.total_cmp(&right.0));
    let normalized_tolerance = tolerance / length_squared.sqrt();
    let mut covered = 0.0_f32;
    for (start, end) in intervals {
        if start > covered + normalized_tolerance {
            return false;
        }
        covered = covered.max(end);
        if covered >= 1.0 - normalized_tolerance {
            return true;
        }
    }
    false
}

fn finite_line_contains(
    container: &CurveGeometry,
    container_range: (f32, f32),
    contained: &CurveGeometry,
    contained_range: (f32, f32),
    tolerance: f32,
) -> bool {
    if !matches!(container, CurveGeometry::Line { .. })
        || !matches!(contained, CurveGeometry::Line { .. })
    {
        return false;
    }
    let start = rcmg_topo::evaluate_curve(container, container_range.0);
    let end = rcmg_topo::evaluate_curve(container, container_range.1);
    let direction = end - start;
    let length_squared = direction.dot(direction);
    if length_squared <= f32::MIN_POSITIVE {
        return false;
    }
    [contained_range.0, contained_range.1]
        .into_iter()
        .all(|parameter| {
            let point = rcmg_topo::evaluate_curve(contained, parameter);
            let normalized = (point - start).dot(direction) / length_squared;
            normalized >= -tolerance
                && normalized <= 1.0 + tolerance
                && (point - (start + direction * normalized.clamp(0.0, 1.0))).length()
                    <= tolerance
        })
}

fn equivalent_finite_curves(
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    tolerance: f32,
) -> bool {
    let first_start = rcmg_topo::evaluate_curve(first, first_range.0);
    let first_end = rcmg_topo::evaluate_curve(first, first_range.1);
    let second_start = rcmg_topo::evaluate_curve(second, second_range.0);
    let second_end = rcmg_topo::evaluate_curve(second, second_range.1);
    let same_direction = if (first_start - second_start).length() <= tolerance
        && (first_end - second_end).length() <= tolerance
    {
        true
    } else if (first_start - second_end).length() <= tolerance
        && (first_end - second_start).length() <= tolerance
    {
        false
    } else {
        return false;
    };
    [0.0_f32, 0.25, 0.5, 0.75, 1.0]
        .into_iter()
        .all(|fraction| {
            let first_parameter =
                first_range.0 + (first_range.1 - first_range.0) * fraction;
            let second_fraction = if same_direction {
                fraction
            } else {
                1.0 - fraction
            };
            let second_parameter =
                second_range.0 + (second_range.1 - second_range.0) * second_fraction;
            (rcmg_topo::evaluate_curve(first, first_parameter)
                - rcmg_topo::evaluate_curve(second, second_parameter))
                .length()
                <= tolerance
        })
}

pub(super) fn authority_curve(
    curve: &CurveGeometry,
    range: (f32, f32),
) -> Option<(ExactIntersectionCurve3, (f32, f32))> {
    match curve {
        CurveGeometry::Line { start, end } => Some((
            ExactIntersectionCurve3::Line(ExactLine {
                origin: *start,
                direction: *end - *start,
            }),
            range,
        )),
        CurveGeometry::Arc { center, radius, .. } => circle_authority(
            *center,
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            *radius,
            range,
        ),
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            ..
        } => circle_authority(
            *center,
            *normal,
            *reference_direction,
            *radius,
            range,
        ),
        CurveGeometry::Nurbs(_)
        | CurveGeometry::SweepRail { .. }
        | CurveGeometry::LoftRail { .. } => None,
    }
}

fn circle_authority(
    center: XYZ<f32>,
    normal: XYZ<f32>,
    reference_direction: XYZ<f32>,
    radius: f32,
    range: (f32, f32),
) -> Option<(ExactIntersectionCurve3, (f32, f32))> {
    let normal_length = normal.length();
    let reference_length = reference_direction.length();
    if normal_length <= f32::EPSILON
        || reference_length <= f32::EPSILON
        || !radius.is_finite()
        || radius <= 0.0
    {
        return None;
    }
    let normal = normal / normal_length;
    let reference_direction = reference_direction / reference_length;
    let canonical_reference = if normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let axis_u = (canonical_reference - normal * canonical_reference.dot(normal)).normalize();
    let axis_v = normal.cross(axis_u);
    let offset = reference_direction.dot(axis_v).atan2(reference_direction.dot(axis_u));
    Some((
        ExactIntersectionCurve3::Circle(ExactCircle3 {
            center,
            normal,
            radius,
        }),
        (range.0 + offset, range.1 + offset),
    ))
}

pub(super) fn boundary_may_enter_other(
    curve: &CurveGeometry,
    range: (f32, f32),
    parameterization: FaceParameterization<'_>,
    domain: &TessellatedParameterFace,
    tolerance: f32,
) -> bool {
    [0.0_f32, 0.25, 0.5, 0.75, 1.0].into_iter().any(|fraction| {
        let parameter = range.0 + (range.1 - range.0) * fraction;
        point_location(
            parameterization,
            domain,
            rcmg_topo::evaluate_curve(curve, parameter),
            tolerance,
        ) == Some(ParameterFaceLocation::Inside)
    })
}

pub(super) fn point_location(
    parameterization: FaceParameterization<'_>,
    domain: &TessellatedParameterFace,
    point: XYZ<f32>,
    tolerance: f32,
) -> Option<ParameterFaceLocation> {
    let uv = parameterization.project(point, tolerance).ok()?;
    Some(domain.classify_periodic(uv, parameterization.u_period()))
}
