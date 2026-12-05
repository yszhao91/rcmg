//! 原空间曲线整段映射认证，保留原生支撑及误差规则。
use super::*;

pub(super) struct SpatialCertificateAnalysis {
    pub(super) certified: bool,
    pub(super) max_residual_bits: Option<u32>,
    pub(super) failure_rule: WholeBoundaryOverlapFailureRule,
}

pub(super) fn certify_spatial_mapping(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    expected_reversed: bool,
    tolerance: f32,
) -> SpatialCertificateAnalysis {
    if matches!(source, CurveGeometry::CircularArc { .. })
        && matches!(boundary, CurveGeometry::CircularArc { .. })
    {
        return match certify_circular_arc_overlap(
            source,
            source_range,
            boundary,
            boundary_range,
            tolerance,
        ) {
            Ok(certificate) if certificate.reversed == expected_reversed => {
                SpatialCertificateAnalysis {
                    certified: true,
                    max_residual_bits: Some(certificate.maximum_error_bound.to_bits()),
                    failure_rule: WholeBoundaryOverlapFailureRule::ParameterOverlapNotCertified,
                }
            }
            Ok(certificate) => SpatialCertificateAnalysis {
                certified: false,
                max_residual_bits: Some(certificate.maximum_error_bound.to_bits()),
                failure_rule:
                    WholeBoundaryOverlapFailureRule::CircularArcParameterDirectionMismatch,
            },
            Err(failure) => SpatialCertificateAnalysis {
                certified: false,
                max_residual_bits: failure
                    .maximum_error_bound
                    .is_finite()
                    .then_some(failure.maximum_error_bound.to_bits()),
                failure_rule: match failure.rule {
                    CircularArcCertificateFailureRule::UnsupportedCurveCombination => {
                        WholeBoundaryOverlapFailureRule::UnsupportedSpatialCurveCombination
                    }
                    CircularArcCertificateFailureRule::InvalidGeometry => {
                        WholeBoundaryOverlapFailureRule::InvalidCircularArcGeometry
                    }
                    CircularArcCertificateFailureRule::DeclaredRangeMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcDeclaredRangeMismatch
                    }
                    CircularArcCertificateFailureRule::SupportMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcSupportMismatch
                    }
                    CircularArcCertificateFailureRule::SweepMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcSweepMismatch
                    }
                    CircularArcCertificateFailureRule::PhaseMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcPhaseMismatch
                    }
                },
            },
        };
    }
    let bounded = match (source, boundary) {
        (CurveGeometry::Nurbs(nurbs), CurveGeometry::CircularArc { .. }) => {
            certify_nurbs_circular_arc(
                nurbs,
                source_range,
                boundary,
                boundary_range,
                expected_reversed,
                tolerance,
            )
        }
        (CurveGeometry::CircularArc { .. }, CurveGeometry::Nurbs(nurbs)) => {
            certify_nurbs_circular_arc(
                nurbs,
                boundary_range,
                source,
                source_range,
                expected_reversed,
                tolerance,
            )
        }
        _ => BoundedSpatialCertificate::Unsupported,
    };
    match bounded {
        BoundedSpatialCertificate::Certified(maximum) => {
            return SpatialCertificateAnalysis {
                certified: true,
                max_residual_bits: Some(maximum.to_bits()),
                failure_rule: WholeBoundaryOverlapFailureRule::ParameterOverlapNotCertified,
            };
        }
        BoundedSpatialCertificate::Rejected(maximum) => {
            return SpatialCertificateAnalysis {
                certified: false,
                max_residual_bits: Some(maximum.to_bits()),
                failure_rule: WholeBoundaryOverlapFailureRule::SpatialCurveMismatch,
            };
        }
        BoundedSpatialCertificate::Unsupported => {}
    }
    if !matches!(source, CurveGeometry::Line { .. })
        || !matches!(boundary, CurveGeometry::Line { .. })
    {
        return SpatialCertificateAnalysis {
            certified: false,
            max_residual_bits: None,
            failure_rule: WholeBoundaryOverlapFailureRule::UnsupportedSpatialCurveCombination,
        };
    }
    let source_points = [
        rcmg_topo::evaluate_curve(source, source_range.0),
        rcmg_topo::evaluate_curve(source, source_range.1),
    ];
    let boundary_points = [
        rcmg_topo::evaluate_curve(boundary, boundary_range.0),
        rcmg_topo::evaluate_curve(boundary, boundary_range.1),
    ];
    let source_extent = (source_points[1] - source_points[0]).length();
    let boundary_extent = (boundary_points[1] - boundary_points[0]).length();
    let maximum_residual = (source_points[0] - boundary_points[0])
        .length()
        .max((source_points[1] - boundary_points[1]).length());
    let certified =
        source_extent > tolerance && boundary_extent > tolerance && maximum_residual <= tolerance;
    SpatialCertificateAnalysis {
        certified,
        max_residual_bits: Some(maximum_residual.to_bits()),
        failure_rule: if certified {
            WholeBoundaryOverlapFailureRule::ParameterOverlapNotCertified
        } else {
            WholeBoundaryOverlapFailureRule::SpatialCurveMismatch
        },
    }
}
