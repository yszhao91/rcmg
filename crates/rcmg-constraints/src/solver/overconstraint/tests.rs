use super::*;
use crate::constraint::{Constraint, ConstraintType};
use crate::geometric::GeometricConstraint;
use crate::inertia::{InertiaTensor, RigidBodyState};
use rcmg_core::{Quat, XYZ};

fn create_body_at(pos: XYZ<f32>) -> RigidBodyState {
    RigidBodyState::new(
        pos,
        Quat::IDENTITY,
        XYZ::ZERO,
        XYZ::ZERO,
        1.0,
        InertiaTensor::from_diagonal(1.0, 1.0, 1.0),
    )
}

fn create_test_body() -> RigidBodyState {
    create_body_at(XYZ::ZERO)
}

#[test]
fn test_detector_creation() {
    let detector = ConstraintSystemDetector::new(1e-6);
    assert_eq!(detector.tolerance, 1e-6);
    assert!(detector.detailed_analysis);
}

#[test]
fn test_empty_constraints() {
    let detector = ConstraintSystemDetector::default();
    let bodies = vec![create_test_body()];
    let analysis = detector.analyze(&[], &bodies);

    assert_eq!(analysis.rank, 0);
    assert_eq!(analysis.constraint_count, 0);
    assert!(!analysis.is_overconstrained);
    assert!(analysis.is_underconstrained);
    assert_eq!(analysis.remaining_dof, 6);
}

#[test]
fn test_single_constraint_independent() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::PointOnPlane {
                point: XYZ::new(1.0, 0.0, 0.0),
                plane_origin: XYZ::new(0.0, 0.0, 0.0),
                plane_normal: XYZ::new(1.0, 0.0, 0.0),
            },
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert_eq!(analysis.rank, 1);
    assert_eq!(analysis.constraint_count, 1);
    assert!(!analysis.is_overconstrained);
    assert!(analysis.is_underconstrained);
    assert_eq!(analysis.redundancy(), 0);
    assert_eq!(analysis.remaining_dof, 12 - 1);
}

#[test]
fn test_identical_constraints_overconstrained() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let normal = XYZ::new(1.0, 0.0, 0.0);
    let plane_origin = XYZ::ZERO;
    let point = XYZ::new(1.0, 0.0, 0.0);

    let constraints = vec![
        Constraint::new(
            1,
            ConstraintType::Geometric {
                constraint: GeometricConstraint::PointOnPlane {
                    point,
                    plane_origin,
                    plane_normal: normal,
                },
            },
            vec![0, 1],
        ),
        Constraint::new(
            2,
            ConstraintType::Geometric {
                constraint: GeometricConstraint::PointOnPlane {
                    point,
                    plane_origin,
                    plane_normal: normal,
                },
            },
            vec![0, 1],
        ),
    ];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(analysis.is_overconstrained);
    assert_eq!(analysis.redundancy(), 1);
}

#[test]
fn test_fixed_body_underdetermined() {
    let detector = ConstraintSystemDetector::default();

    let fixed_body = create_test_body();

    let constraints = vec![];

    let analysis = detector.analyze(&constraints, &[fixed_body]);

    assert!(analysis.is_underconstrained);
    assert_eq!(analysis.remaining_dof, 6);
}

#[test]
fn test_fully_constrained_2d() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let constraints = vec![
        Constraint::new(
            1,
            ConstraintType::Geometric {
                constraint: GeometricConstraint::Distance {
                    point1: XYZ::new(0.0, 0.0, 0.0),
                    point2: XYZ::new(1.0, 0.0, 0.0),
                    distance: 1.0,
                },
            },
            vec![0, 1],
        ),
        Constraint::new(
            2,
            ConstraintType::Geometric {
                constraint: GeometricConstraint::Parallel {
                    vector1: XYZ::new(0.0, 0.0, 1.0),
                    vector2: XYZ::new(0.0, 0.0, 1.0),
                },
            },
            vec![0, 1],
        ),
    ];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
    assert!(analysis.is_underconstrained);
}

#[test]
fn test_analysis_result() {
    let analysis = ConstraintSystemAnalysis::new(2, 3, 12, vec![2], vec![0, 1]);

    assert_eq!(analysis.rank, 2);
    assert_eq!(analysis.constraint_count, 3);
    assert!(analysis.is_overconstrained);
    assert!(analysis.is_underconstrained);
    assert_eq!(analysis.redundancy(), 1);
    assert_eq!(analysis.independent_count(), 2);
    assert_eq!(analysis.remaining_dof, 10);
}

#[test]
fn test_is_overconstrained_method() {
    let detector = ConstraintSystemDetector::default();
    let constraints = vec![];
    let bodies = vec![create_test_body()];

    assert!(!detector.is_overconstrained(&constraints, &bodies));
}

#[test]
fn test_is_underconstrained_method() {
    let detector = ConstraintSystemDetector::default();
    let constraints = vec![];
    let bodies = vec![create_test_body()];

    assert!(detector.is_underconstrained(&constraints, &bodies));
}

#[test]
fn test_get_redundant_constraints_method() {
    let detector = ConstraintSystemDetector::default();
    let constraints = vec![];
    let bodies = vec![create_test_body()];

    assert!(detector
        .get_redundant_constraints(&constraints, &bodies)
        .is_empty());
}

#[test]
fn test_get_remaining_dof_method() {
    let detector = ConstraintSystemDetector::default();
    let constraints = vec![];
    let bodies = vec![create_test_body()];

    assert_eq!(detector.get_remaining_dof(&constraints, &bodies), 6);
}

#[test]
fn test_multiple_independent_constraints() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![
        create_test_body(),
        create_body_at(XYZ::new(1.0, 0.0, 0.0)),
        create_body_at(XYZ::new(2.0, 0.0, 0.0)),
    ];

    let constraints = vec![
        Constraint::new(
            1,
            ConstraintType::Geometric {
                constraint: GeometricConstraint::Distance {
                    point1: XYZ::new(0.0, 0.0, 0.0),
                    point2: XYZ::new(1.0, 0.0, 0.0),
                    distance: 1.0,
                },
            },
            vec![0, 1],
        ),
        Constraint::new(
            2,
            ConstraintType::Geometric {
                constraint: GeometricConstraint::Distance {
                    point1: XYZ::new(1.0, 0.0, 0.0),
                    point2: XYZ::new(2.0, 0.0, 0.0),
                    distance: 1.0,
                },
            },
            vec![1, 2],
        ),
    ];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
    assert_eq!(analysis.redundancy(), 0);
}

#[test]
fn test_perpendicular_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Perpendicular {
                vector1: XYZ::new(1.0, 0.0, 0.0),
                vector2: XYZ::new(0.0, 1.0, 0.0),
            },
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
    assert_eq!(analysis.rank, 1);
}

#[test]
fn test_angle_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Angle {
                vector1: XYZ::new(1.0, 0.0, 0.0),
                vector2: XYZ::new(0.0, 1.0, 0.0),
                angle: 15_708.0 / 10_000.0,
            },
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
}

#[test]
fn test_concentric_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Concentric {
                center1: XYZ::new(0.0, 0.0, 0.0),
                center2: XYZ::new(1.0, 0.0, 0.0),
                axis_direction: XYZ::new(0.0, 0.0, 1.0),
            },
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
}

#[test]
fn test_coincident_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Coincident {
                point1: XYZ::new(0.0, 0.0, 0.0),
                point2: XYZ::new(1.0, 0.0, 0.0),
                normal: None,
            },
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
}

#[test]
fn test_symmetric_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Symmetric {
                point1: XYZ::new(-1.0, 0.0, 0.0),
                point2: XYZ::new(1.0, 0.0, 0.0),
                plane_origin: XYZ::new(0.0, 0.0, 0.0),
                plane_normal: XYZ::new(1.0, 0.0, 0.0),
            },
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
}

#[test]
fn test_tangent_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(2.0, 0.0, 0.0))];

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Tangent {
                point1: XYZ::new(1.0, 0.0, 0.0),
                point2: XYZ::new(1.0, 0.0, 0.0),
                normal: XYZ::new(1.0, 0.0, 0.0),
                radius1: 1.0,
                radius2: 1.0,
            },
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
}

#[test]
fn test_contact_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    let contact_point =
        crate::contact::ContactPoint::new(XYZ::new(0.5, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0), -0.1);

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Contact {
            contact: contact_point,
            restitution: 0.3,
            friction: 0.5,
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
    assert_eq!(analysis.rank, 1);
}

#[test]
fn test_joint_constraint() {
    let detector = ConstraintSystemDetector::default();

    let bodies = vec![create_test_body(), create_body_at(XYZ::new(1.0, 0.0, 0.0))];

    use crate::kinematic::JointType;

    let constraints = vec![Constraint::new(
        1,
        ConstraintType::Joint {
            joint_type: JointType::Hinge {
                axis: XYZ::new(0.0, 0.0, 1.0),
                angle_limits: None,
            },
            anchor_a: XYZ::new(0.5, 0.0, 0.0),
            anchor_b: XYZ::new(-0.5, 0.0, 0.0),
            ref_orientation_a: Quat::IDENTITY,
            ref_orientation_b: Quat::IDENTITY,
        },
        vec![0, 1],
    )];

    let analysis = detector.analyze(&constraints, &bodies);

    assert!(!analysis.is_overconstrained);
}
