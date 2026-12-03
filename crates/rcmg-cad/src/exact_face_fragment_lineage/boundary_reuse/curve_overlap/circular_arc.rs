use rcmg_core::XYZ;
mod native_gap;
pub(crate) use native_gap::certify_native_gap_mapping;
use rcmg_topo::CurveGeometry;

const NORMALIZATION_FLOOR: f32 = 1.0e-12;

/// 圆弧全区间等价证书。
///
/// `maximum_error_bound` 是解析上界：对归一化区间中的任意位置，源圆弧与
/// 边界圆弧对应点的距离都不超过该值。证书不依赖离散采样。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CircularArcCertificate {
    pub(in crate::exact_face_fragment_lineage::boundary_reuse) reversed: bool,
    pub(in crate::exact_face_fragment_lineage::boundary_reuse) phase: f32,
    pub(in crate::exact_face_fragment_lineage::boundary_reuse) maximum_error_bound: f32,
}

/// 圆弧解析证书失败的精确规则。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CircularArcCertificateFailureRule {
    UnsupportedCurveCombination,
    InvalidGeometry,
    DeclaredRangeMismatch,
    SupportMismatch,
    SweepMismatch,
    PhaseMismatch,
}

/// 带误差事实的证书失败，供上层结构化诊断使用。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CircularArcCertificateFailure {
    pub(in crate::exact_face_fragment_lineage::boundary_reuse) rule:
        CircularArcCertificateFailureRule,
    pub(in crate::exact_face_fragment_lineage::boundary_reuse) maximum_error_bound: f32,
}

#[derive(Clone, Copy, Debug)]
struct CircularArcData {
    center: XYZ<f32>,
    x: XYZ<f32>,
    y: XYZ<f32>,
    normal: XYZ<f32>,
    radius: f32,
    declared_range: (f32, f32),
}

#[derive(Clone, Copy, Debug)]
struct DirectionCandidate {
    reversed: bool,
    phase: f32,
    support_error_bound: f32,
}

/// 为两条 `CircularArc` 建立同向或反向的全区间解析等价证书。
pub(crate) fn certify_circular_arc_overlap(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    tolerance: f32,
) -> Result<CircularArcCertificate, CircularArcCertificateFailure> {
    let effective_tolerance =
        coordinate_roundoff_budget(source, source_range, boundary, boundary_range, tolerance)?;
    let source = circular_arc_data(source)?;
    let boundary = circular_arc_data(boundary)?;
    if !valid_range(source_range)
        || !valid_range(boundary_range)
        || !tolerance.is_finite()
        || tolerance < 0.0
    {
        return Err(failure(CircularArcCertificateFailureRule::InvalidGeometry));
    }
    if !range_within_declared(source_range, source.declared_range)
        || !range_within_declared(boundary_range, boundary.declared_range)
    {
        return Err(failure(
            CircularArcCertificateFailureRule::DeclaredRangeMismatch,
        ));
    }

    let same = direction_candidate(source, boundary, false);
    let reversed = direction_candidate(source, boundary, true);
    if same.support_error_bound > effective_tolerance
        && reversed.support_error_bound > effective_tolerance
    {
        let closest = closest_candidate(same, reversed);
        return Err(candidate_failure(
            CircularArcCertificateFailureRule::SupportMismatch,
            closest.support_error_bound,
        ));
    }

    let mut candidates = [same, reversed];
    candidates.sort_by(|left, right| {
        left.support_error_bound
            .total_cmp(&right.support_error_bound)
            .then_with(|| left.reversed.cmp(&right.reversed))
    });
    let mut best_phase_failure = None;
    let mut saw_matching_sweep = false;
    for candidate in candidates {
        if candidate.support_error_bound > effective_tolerance {
            continue;
        }
        if !sweep_direction_matches(source_range, boundary_range, candidate.reversed) {
            continue;
        }
        saw_matching_sweep = true;
        let interval_error = interval_mapping_error_bound(
            source_range,
            boundary_range,
            candidate.phase,
            candidate.reversed,
            source.radius.max(boundary.radius),
        );
        let maximum_error_bound = candidate.support_error_bound + interval_error;
        if maximum_error_bound <= effective_tolerance {
            return Ok(CircularArcCertificate {
                reversed: candidate.reversed,
                phase: candidate.phase,
                maximum_error_bound,
            });
        }
        let current = candidate_failure(
            CircularArcCertificateFailureRule::PhaseMismatch,
            maximum_error_bound,
        );
        if best_phase_failure.is_none_or(|best: CircularArcCertificateFailure| {
            current.maximum_error_bound < best.maximum_error_bound
        }) {
            best_phase_failure = Some(current);
        }
    }

    if saw_matching_sweep {
        Err(best_phase_failure
            .unwrap_or_else(|| failure(CircularArcCertificateFailureRule::PhaseMismatch)))
    } else {
        let closest = closest_candidate(same, reversed);
        Err(candidate_failure(
            CircularArcCertificateFailureRule::SweepMismatch,
            closest.support_error_bound,
        ))
    }
}

fn coordinate_roundoff_budget(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    tolerance: f32,
) -> Result<f32, CircularArcCertificateFailure> {
    if !tolerance.is_finite() || tolerance < 0.0 {
        return Err(failure(CircularArcCertificateFailureRule::InvalidGeometry));
    }
    let source_points = [
        rcmg_topo::evaluate_curve(source, source_range.0),
        rcmg_topo::evaluate_curve(source, source_range.1),
    ];
    let boundary_points = [
        rcmg_topo::evaluate_curve(boundary, boundary_range.0),
        rcmg_topo::evaluate_curve(boundary, boundary_range.1),
    ];
    source_points
        .into_iter()
        .zip(boundary_points)
        .filter_map(|(source, boundary)| {
            crate::exact_numeric_tolerance::accumulated_tolerance_budget(
                0.0, tolerance, source, boundary,
            )
        })
        .max_by(f32::total_cmp)
        .ok_or_else(|| failure(CircularArcCertificateFailureRule::InvalidGeometry))
}

fn circular_arc_data(
    curve: &CurveGeometry,
) -> Result<CircularArcData, CircularArcCertificateFailure> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        start_angle,
        end_angle,
    } = curve
    else {
        return Err(failure(
            CircularArcCertificateFailureRule::UnsupportedCurveCombination,
        ));
    };
    if !finite_xyz(*center)
        || !finite_xyz(*normal)
        || !finite_xyz(*reference_direction)
        || !radius.is_finite()
        || *radius <= 0.0
        || !start_angle.is_finite()
        || !end_angle.is_finite()
        || start_angle == end_angle
    {
        return Err(failure(CircularArcCertificateFailureRule::InvalidGeometry));
    }
    let normal_length = normal.length();
    let reference_length = reference_direction.length();
    if normal_length <= NORMALIZATION_FLOOR || reference_length <= NORMALIZATION_FLOOR {
        return Err(failure(CircularArcCertificateFailureRule::InvalidGeometry));
    }
    let supplied_normal = *normal / normal_length;
    let x = *reference_direction / reference_length;
    let y_raw = supplied_normal.cross(x);
    let y_length = y_raw.length();
    if y_length <= NORMALIZATION_FLOOR {
        return Err(failure(CircularArcCertificateFailureRule::InvalidGeometry));
    }
    let y = y_raw / y_length;
    let canonical_normal = x.cross(y);
    let canonical_length = canonical_normal.length();
    if canonical_length <= NORMALIZATION_FLOOR {
        return Err(failure(CircularArcCertificateFailureRule::InvalidGeometry));
    }
    Ok(CircularArcData {
        center: *center,
        x,
        y,
        normal: canonical_normal / canonical_length,
        radius: *radius,
        declared_range: (*start_angle, *end_angle),
    })
}

fn direction_candidate(
    source: CircularArcData,
    boundary: CircularArcData,
    reversed: bool,
) -> DirectionCandidate {
    // 参考方向差被解析为相位；反向参数仅改变正弦基向量的符号。
    let phase = source.x.dot(boundary.y).atan2(source.x.dot(boundary.x));
    let (sin_phase, cos_phase) = phase.sin_cos();
    let boundary_a = (boundary.x * cos_phase + boundary.y * sin_phase) * boundary.radius;
    let mut boundary_b = (-boundary.x * sin_phase + boundary.y * cos_phase) * boundary.radius;
    if reversed {
        boundary_b = -boundary_b;
    }
    let source_a = source.x * source.radius;
    let source_b = source.y * source.radius;
    let center_error = (source.center - boundary.center).length();
    let radius_error = (source.radius - boundary.radius).abs();
    let orientation = if reversed { -1.0 } else { 1.0 };
    let normal_plane_error = source.radius.max(boundary.radius)
        * (1.0 - orientation * source.normal.dot(boundary.normal)).abs();
    let support_error_bound = center_error
        + radius_error
        + normal_plane_error
        + (source_a - boundary_a).length()
        + (source_b - boundary_b).length();
    DirectionCandidate {
        reversed,
        phase,
        support_error_bound,
    }
}

fn interval_mapping_error_bound(
    source_range: (f32, f32),
    boundary_range: (f32, f32),
    phase: f32,
    reversed: bool,
    radius: f32,
) -> f32 {
    let direction = if reversed { -1.0 } else { 1.0 };
    let expected_start = direction * source_range.0 + phase;
    let turns = ((boundary_range.0 - expected_start) / core::f32::consts::TAU).round();
    let lifted_phase = phase + turns * core::f32::consts::TAU;
    let start_error = (boundary_range.0 - (direction * source_range.0 + lifted_phase)).abs();
    let end_error = (boundary_range.1 - (direction * source_range.1 + lifted_phase)).abs();
    // 两端相位误差之间是仿射函数，其绝对值最大值必在端点取得；
    // 圆周弦长不超过 radius * |delta_angle|，故该值覆盖完整区间。
    radius * start_error.max(end_error)
}

fn sweep_direction_matches(
    source_range: (f32, f32),
    boundary_range: (f32, f32),
    reversed: bool,
) -> bool {
    let expected = if reversed {
        source_range.0 - source_range.1
    } else {
        source_range.1 - source_range.0
    };
    expected.signum() == (boundary_range.1 - boundary_range.0).signum()
}

fn range_within_declared(requested: (f32, f32), declared: (f32, f32)) -> bool {
    let requested_midpoint = 0.5 * (requested.0 + requested.1);
    let declared_midpoint = 0.5 * (declared.0 + declared.1);
    let turns = ((declared_midpoint - requested_midpoint) / core::f32::consts::TAU).round();
    let shift = turns * core::f32::consts::TAU;
    let requested_low = (requested.0 + shift).min(requested.1 + shift);
    let requested_high = (requested.0 + shift).max(requested.1 + shift);
    let declared_low = declared.0.min(declared.1);
    let declared_high = declared.0.max(declared.1);
    requested_low >= declared_low && requested_high <= declared_high
}

fn valid_range(range: (f32, f32)) -> bool {
    range.0.is_finite() && range.1.is_finite() && range.0 != range.1
}

fn finite_xyz(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn closest_candidate(same: DirectionCandidate, reversed: DirectionCandidate) -> DirectionCandidate {
    if same.support_error_bound <= reversed.support_error_bound {
        same
    } else {
        reversed
    }
}

fn candidate_failure(
    rule: CircularArcCertificateFailureRule,
    maximum_error_bound: f32,
) -> CircularArcCertificateFailure {
    CircularArcCertificateFailure {
        rule,
        maximum_error_bound,
    }
}

fn failure(rule: CircularArcCertificateFailureRule) -> CircularArcCertificateFailure {
    CircularArcCertificateFailure {
        rule,
        maximum_error_bound: f32::INFINITY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc(
        center: XYZ<f32>,
        normal: XYZ<f32>,
        reference_direction: XYZ<f32>,
        radius: f32,
        range: (f32, f32),
    ) -> CurveGeometry {
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle: range.0,
            end_angle: range.1,
        }
    }

    #[test]
    fn rotated_coordinate_frames_receive_an_analytic_same_direction_certificate() {
        let center = XYZ::new(3.0, -2.0, 5.0);
        let normal = XYZ::new(1.0, 2.0, 3.0);
        let x = XYZ::new(2.0, -1.0, 0.0) / 5.0_f32.sqrt();
        let n = normal / normal.length();
        let y = n.cross(x) / n.cross(x).length();
        let phase = 0.63_f32;
        let (sin_phase, cos_phase) = phase.sin_cos();
        let boundary_x = x * cos_phase + y * sin_phase;
        let source = arc(center, normal, x, 7.0, (-0.4, 1.7));
        let boundary = arc(center, normal, boundary_x, 7.0, (-1.03, 1.07));

        let certificate =
            certify_circular_arc_overlap(&source, (-0.4, 1.7), &boundary, (-1.03, 1.07), 1.0e-4)
                .expect("旋转参考坐标应由解析相位映射证明");

        assert!(!certificate.reversed);
        assert!(certificate.maximum_error_bound <= 1.0e-4);
        assert!((certificate.phase + phase).abs() <= 1.0e-5);
    }

    #[test]
    fn opposite_normal_receives_a_reversed_parameter_certificate() {
        let source = arc(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            4.0,
            (0.2, 1.4),
        );
        let boundary = arc(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, -1.0),
            XYZ::new(1.0, 0.0, 0.0),
            4.0,
            (-1.4, -0.2),
        );

        let certificate =
            certify_circular_arc_overlap(&source, (0.2, 1.4), &boundary, (-0.2, -1.4), 1.0e-6)
                .expect("反向参数圆弧应得到解析证书");

        assert!(certificate.reversed);
        assert!(certificate.maximum_error_bound <= 1.0e-6);
    }

    #[test]
    fn partial_arc_cannot_impersonate_a_full_arc() {
        let full = arc(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            2.0,
            (0.0, core::f32::consts::TAU),
        );
        let partial = arc(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            2.0,
            (0.0, core::f32::consts::PI),
        );

        let error = certify_circular_arc_overlap(
            &full,
            (0.0, core::f32::consts::TAU),
            &partial,
            (0.0, core::f32::consts::PI),
            1.0e-6,
        )
        .expect_err("半圆不得获得整圆的全区间证书");

        assert_eq!(error.rule, CircularArcCertificateFailureRule::PhaseMismatch);
    }

    #[test]
    fn nearby_but_distinct_circles_are_rejected() {
        let source = arc(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            5.0,
            (0.1, 2.1),
        );
        let boundary = arc(
            XYZ::new(0.0, 0.0, 2.0e-4),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            5.0002,
            (0.1, 2.1),
        );

        let error =
            certify_circular_arc_overlap(&source, (0.1, 2.1), &boundary, (0.1, 2.1), 1.0e-6)
                .expect_err("超出公差的近似圆不得获得等价证书");

        assert_eq!(
            error.rule,
            CircularArcCertificateFailureRule::SupportMismatch
        );
    }
}
