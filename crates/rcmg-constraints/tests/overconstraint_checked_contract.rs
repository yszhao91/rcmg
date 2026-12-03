//! 通过真实约束入口区分合法零系统、数值失败和正常冗余识别。
use rcmg_constraints::{
    Constraint, ConstraintSystemDetector, ConstraintType, ContactPoint, InertiaTensor,
    RankAnalysisMethod, RigidBodyState,
};
use rcmg_core::{Quat, XYZ};
use rcmg_linalg::LinearAlgebraError;

fn body() -> RigidBodyState {
    RigidBodyState::new(
        XYZ::ZERO,
        Quat::IDENTITY,
        XYZ::ZERO,
        XYZ::ZERO,
        1.0,
        InertiaTensor::from_diagonal(1.0, 1.0, 1.0),
    )
}
fn contact(id: u64, normal: XYZ<f32>) -> Constraint {
    Constraint::new(
        id,
        ConstraintType::Contact {
            contact: ContactPoint::new(XYZ::ZERO, normal, -0.1),
            restitution: 0.0,
            friction: 0.0,
        },
        vec![0, 1],
    )
}

#[test]
fn checked_qr_and_svd_refuse_nonfinite_jacobian() {
    let mut c = contact(1, XYZ::X);
    let ConstraintType::Contact { contact, .. } = &mut c.constraint_type else {
        unreachable!()
    };
    contact.normal.x = f32::NAN;
    for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
        let result = ConstraintSystemDetector::default()
            .with_method(method)
            .try_analyze(core::slice::from_ref(&c), &[body(), body()]);
        assert!(matches!(result, Err(LinearAlgebraError::NonFiniteInput)));
    }
}

#[test]
fn invalid_options_and_zero_svd_budget_are_not_silently_repaired() {
    for tolerance in [f32::NAN, 0.0, -1.0, 1.0] {
        assert!(matches!(
            ConstraintSystemDetector::new(tolerance).try_analyze(&[], &[]),
            Err(LinearAlgebraError::InvalidOptions)
        ));
    }
    let detector = ConstraintSystemDetector {
        svd_max_iterations: 0,
        ..ConstraintSystemDetector::default().with_svd_method()
    };
    assert!(matches!(
        detector.try_analyze(&[contact(1, XYZ::X)], &[body(), body()]),
        Err(LinearAlgebraError::InvalidOptions)
    ));
}

#[test]
fn valid_empty_system_retains_real_zero_rank_and_degrees_of_freedom() {
    for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
        let result = ConstraintSystemDetector::default()
            .with_method(method)
            .try_analyze(&[], &[body()])
            .unwrap();
        assert_eq!(result.rank, 0);
        assert_eq!(result.remaining_dof, 6);
        assert!(!result.is_overconstrained);
    }
}

#[test]
fn normal_redundancy_identification_preserves_independent_row_space() {
    let constraints = [contact(1, XYZ::X), contact(2, XYZ::Y), contact(3, XYZ::X)];
    for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
        let result = ConstraintSystemDetector::default()
            .with_method(method)
            .try_analyze(&constraints, &[body(), body()])
            .unwrap();
        assert_eq!(result.rank, 2);
        assert_eq!(result.remaining_dof, 10);
        assert_eq!(result.redundant_constraints.len(), 1);
        assert_eq!(result.independent_constraints.len(), 2);
        assert!(result.independent_constraints.contains(&1));
        assert!([0, 2].contains(&result.redundant_constraints[0]));
        assert!(result.is_overconstrained);
    }
}

#[test]
fn public_svd_reports_unconverged_budget_without_publishing_analysis() {
    let constraints = [
        contact(1, XYZ::new(1.0, 2.0, 3.0)),
        contact(2, XYZ::new(4.0, 5.0, 6.0)),
        contact(3, XYZ::new(7.0, 8.0, 10.0)),
    ];
    let detector = ConstraintSystemDetector {
        svd_max_iterations: 1,
        ..ConstraintSystemDetector::default().with_svd_method()
    };
    assert!(matches!(
        detector.try_analyze(&constraints, &[body(), body()]),
        Err(LinearAlgebraError::NoConvergence)
    ));
    let converged = ConstraintSystemDetector::default()
        .with_svd_method()
        .try_analyze(&constraints, &[body(), body()])
        .unwrap();
    assert_eq!(converged.rank, 3);
}

#[test]
#[should_panic(expected = "约束秩分析失败")]
fn legacy_analysis_panics_explicitly_instead_of_returning_a_successful_fallback() {
    ConstraintSystemDetector::new(f32::NAN).analyze(&[contact(1, XYZ::X)], &[body(), body()]);
}

#[test]
fn zero_dof_cannot_hide_nonfinite_contact_source() {
    let fixed = RigidBodyState::static_body(XYZ::ZERO, Quat::IDENTITY);
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut constraint = contact(1, XYZ::X);
        let ConstraintType::Contact { contact, .. } = &mut constraint.constraint_type else {
            unreachable!()
        };
        contact.normal.x = value;
        for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
            assert!(matches!(
                ConstraintSystemDetector::default()
                    .with_method(method)
                    .try_analyze(core::slice::from_ref(&constraint), &[fixed, fixed]),
                Err(LinearAlgebraError::NonFiniteInput)
            ));
        }
    }
}

#[test]
fn invalid_inverse_mass_cannot_be_reclassified_as_static_even_without_constraints() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut invalid = body();
        invalid.inv_mass = value;
        for constraints in [vec![], vec![contact(1, XYZ::X)]] {
            for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
                assert!(matches!(
                    ConstraintSystemDetector::default()
                        .with_method(method)
                        .try_analyze(&constraints, &[invalid, invalid]),
                    Err(LinearAlgebraError::NonFiniteInput)
                ));
            }
        }
    }
    let mut negative = body();
    negative.inv_mass = -1.0;
    assert!(matches!(
        ConstraintSystemDetector::default().try_analyze(&[], &[negative]),
        Err(LinearAlgebraError::InvalidOptions)
    ));
}

#[test]
fn invalid_body_references_cannot_be_skipped_into_zero_rows() {
    let fixed = RigidBodyState::static_body(XYZ::ZERO, Quat::IDENTITY);
    for bodies in [[body(), body()], [fixed, fixed]] {
        for indices in [vec![2, 3], vec![0, 1, 2]] {
            let mut constraint = contact(1, XYZ::X);
            constraint.body_indices = indices;
            for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
                assert!(matches!(
                    ConstraintSystemDetector::default()
                        .with_method(method)
                        .try_analyze(core::slice::from_ref(&constraint), &bodies),
                    Err(LinearAlgebraError::DimensionMismatch)
                ));
            }
        }
    }
}

#[test]
fn valid_zero_dof_preserves_rank_and_redundancy_contract() {
    let fixed = RigidBodyState::static_body(XYZ::ZERO, Quat::IDENTITY);
    for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
        let analysis = ConstraintSystemDetector::default()
            .with_method(method)
            .try_analyze(&[contact(1, XYZ::X)], &[fixed, fixed])
            .unwrap();
        assert_eq!(analysis.rank, 0);
        assert_eq!(analysis.total_dof, 0);
        assert_eq!(analysis.remaining_dof, 0);
        assert_eq!(analysis.redundant_constraints, vec![0]);
        assert!(analysis.independent_constraints.is_empty());
        assert_eq!(analysis.method_used, method);
    }
}

#[test]
fn nonfinite_geometry_and_body_positions_are_checked_before_zero_dof_return() {
    let fixed = RigidBodyState::static_body(XYZ::ZERO, Quat::IDENTITY);
    let constraint = Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: rcmg_constraints::GeometricConstraint::PointOnPlane {
                point: XYZ::ZERO,
                plane_origin: XYZ::ZERO,
                plane_normal: XYZ::new(f32::NAN, 0.0, 1.0),
            },
        },
        vec![0, 1],
    );
    assert!(matches!(
        ConstraintSystemDetector::default().try_analyze(&[constraint], &[fixed, fixed]),
        Err(LinearAlgebraError::NonFiniteInput)
    ));
    let mut invalid = fixed;
    invalid.position.x = f32::NAN;
    assert!(matches!(
        ConstraintSystemDetector::default().try_analyze(&[], &[invalid]),
        Err(LinearAlgebraError::NonFiniteInput)
    ));
}

#[test]
fn summary_and_detailed_reports_agree_on_diagnosis_with_or_without_active_dof() {
    let fixed = RigidBodyState::static_body(XYZ::ZERO, Quat::IDENTITY);
    let constraints = [contact(1, XYZ::X), contact(2, XYZ::Y), contact(3, XYZ::X)];
    for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
        for bodies in [[body(), body()], [fixed, fixed]] {
            let detailed = ConstraintSystemDetector::default()
                .with_method(method)
                .try_analyze(&constraints, &bodies)
                .unwrap();
            let summary = ConstraintSystemDetector {
                detailed_analysis: false,
                ..ConstraintSystemDetector::default().with_method(method)
            }
            .try_analyze(&constraints, &bodies)
            .unwrap();
            assert_eq!(summary.rank, detailed.rank);
            assert_eq!(summary.remaining_dof, detailed.remaining_dof);
            assert_eq!(summary.is_overconstrained, detailed.is_overconstrained);
            assert!(summary.is_overconstrained);
            assert_eq!(summary.is_underconstrained, detailed.is_underconstrained);
            assert_eq!(summary.redundancy(), detailed.redundancy());
            assert_eq!(summary.independent_count(), detailed.independent_count());
            assert!(summary.redundant_constraints.is_empty());
            assert!(summary.independent_constraints.is_empty());
        }
    }
}

#[test]
fn empty_report_preserves_selected_method_and_spectrum_identity() {
    for method in [RankAnalysisMethod::QR, RankAnalysisMethod::SVD] {
        for detailed_analysis in [false, true] {
            for bodies in [vec![], vec![body()]] {
                let report = ConstraintSystemDetector {
                    detailed_analysis,
                    ..ConstraintSystemDetector::default().with_method(method)
                }
                .try_analyze(&[], &bodies)
                .unwrap();
                assert_eq!(report.method_used, method);
                assert_eq!(report.rank, 0);
                assert_eq!(report.remaining_dof, bodies.len() * 6);
                assert!(!report.is_overconstrained);
                match method {
                    RankAnalysisMethod::SVD => {
                        assert_eq!(report.singular_values, Some(vec![]));
                        assert_eq!(report.condition_number, Some(0.0));
                    }
                    RankAnalysisMethod::QR => {
                        assert!(report.singular_values.is_none());
                        assert!(report.condition_number.is_none());
                    }
                }
            }
        }
    }
}
