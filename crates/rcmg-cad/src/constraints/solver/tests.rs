//! 约束求解器集成测试。

use rcmg_curve::ParametricCurve;

use super::*;
use crate::constraints::{AngleBranch, Constraint, GeometricEntity};
use rcmg_core::XYZ;
use rcmg_curve::CurveControl;

#[test]
fn dog_leg_solves_disconnected_regions() {
    let mut solver = ConstraintSolver::new().with_params(SolverParams {
        method: SolverMethod::DogLeg,
        ..SolverParams::default()
    });
    let a = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
    let b = solver.add_entity(GeometricEntity::Point(XYZ::new(1.0, 0.0, 0.0)));
    let c = solver.add_entity(GeometricEntity::Point(XYZ::new(10.0, 0.0, 0.0)));
    solver.fix_entity(a);
    solver
        .add_constraint(Constraint::Distance {
            entity_a: a,
            entity_b: b,
            distance: 3.0,
        })
        .unwrap();
    solver
        .add_constraint(Constraint::LockCoordinate {
            entity: c,
            axis: crate::constraints::ConstraintAxis::X,
            value: 12.0,
        })
        .unwrap();
    let result = solver.solve().unwrap();
    assert!(result.converged, "分区 Dog-Leg 未收敛: {result:#?}");
    assert_eq!(result.region_count, 2);
}

#[test]
fn angle_branches_distinguish_minor_reflex_and_orientation() {
    let entities = vec![
        GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)),
        GeometricEntity::Point(XYZ::new(1.0, 0.0, 0.0)),
        GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)),
        GeometricEntity::Point(XYZ::new(0.0, -1.0, 0.0)),
    ];
    let normal = XYZ::new(0.0, 0.0, 1.0);
    for (branch, angle) in [
        (AngleBranch::Minor, core::f32::consts::FRAC_PI_2),
        (
            AngleBranch::Reflex,
            core::f32::consts::TAU - core::f32::consts::FRAC_PI_2,
        ),
        (
            AngleBranch::CounterClockwise,
            core::f32::consts::TAU - core::f32::consts::FRAC_PI_2,
        ),
        (AngleBranch::Clockwise, core::f32::consts::FRAC_PI_2),
    ] {
        let constraint = Constraint::AnglePoints {
            a0: crate::constraints::EntityId(0),
            a1: crate::constraints::EntityId(1),
            b0: crate::constraints::EntityId(2),
            b1: crate::constraints::EntityId(3),
            angle,
            branch,
            plane_normal: normal,
        };
        let residual = super::dimensional_residual::one(&constraint, &entities).unwrap();
        assert!(residual[0].abs() <= 1.0e-6, "{branch:?}: {}", residual[0]);
    }
}

#[test]
fn directed_arc_dimensions_preserve_reflex_sweep() {
    let entities = vec![
        GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)),
        GeometricEntity::Point(XYZ::new(2.0, 0.0, 0.0)),
        GeometricEntity::Point(XYZ::new(-1.0, -3.0_f32.sqrt(), 0.0)),
    ];
    let center = crate::constraints::EntityId(0);
    let start = crate::constraints::EntityId(1);
    let end = crate::constraints::EntityId(2);
    let normal = XYZ::new(0.0, 0.0, 1.0);
    let sweep = 4.0 * core::f32::consts::FRAC_PI_3;

    for constraint in [
        Constraint::ArcSweepAnglePoints {
            center,
            start,
            end,
            angle: sweep,
            branch: AngleBranch::CounterClockwise,
            plane_normal: normal,
        },
        Constraint::ArcLengthPoints {
            center,
            start,
            end,
            length: 2.0 * sweep,
            branch: AngleBranch::CounterClockwise,
            plane_normal: normal,
        },
    ] {
        let residual = super::dimensional_residual::one(&constraint, &entities).unwrap();
        assert!(
            residual[0].abs() <= 1.0e-6,
            "{} residual = {}",
            constraint.kind_name(),
            residual[0]
        );
    }
}

#[test]
fn planar_symmetry_exposes_only_its_two_independent_equations() {
    let entities = vec![
        GeometricEntity::Point(XYZ::new(-2.0, 3.0, 0.0)),
        GeometricEntity::Point(XYZ::new(2.0, 3.0, 0.0)),
        GeometricEntity::Point(XYZ::new(0.0, -1.0, 0.0)),
        GeometricEntity::Point(XYZ::new(0.0, 1.0, 0.0)),
    ];
    let constraint = Constraint::PlanarSymmetricPoints {
        a: crate::constraints::EntityId(0),
        b: crate::constraints::EntityId(1),
        axis_start: crate::constraints::EntityId(2),
        axis_end: crate::constraints::EntityId(3),
        plane_normal: XYZ::new(0.0, 0.0, 1.0),
    };
    let residual = super::relation_residual::one(&constraint, &entities).unwrap();
    assert_eq!(constraint.equation_count(), 2);
    assert_eq!(residual.len(), 2);
    assert!(residual.iter().all(|value| value.abs() <= 1.0e-6));

    let mut solver = ConstraintSolver::new();
    for entity in entities {
        solver.add_entity(entity);
    }
    solver.fix_entity(crate::constraints::EntityId(2));
    solver.fix_entity(crate::constraints::EntityId(3));
    solver.add_constraint(constraint).unwrap();
    let analysis = solver.analyze_redundancy().unwrap();
    assert_eq!(analysis.equation_count, 2);
    assert_eq!(analysis.rank, 2);
    assert!(analysis.redundant_constraint_indices.is_empty());
}

#[test]
fn conflict_isolation_rebuilds_candidate_entity_graph() {
    let mut solver = ConstraintSolver::new();
    for index in 0..9 {
        solver.add_entity(GeometricEntity::Point(XYZ::new(index as f32, 0.0, 0.0)));
    }
    solver.fix_entity(crate::constraints::EntityId(0));
    for value in [8.0, 9.0] {
        solver
            .add_constraint(Constraint::LockCoordinate {
                entity: crate::constraints::EntityId(8),
                axis: crate::constraints::ConstraintAxis::X,
                value,
            })
            .unwrap();
    }

    let analysis = solver
        .analyze_conflicts(ConflictAnalysisOptions::default())
        .unwrap();
    assert_eq!(analysis.regions.len(), 1);
    assert_eq!(analysis.regions[0].conflict_indices, vec![0, 1]);
}

#[test]
fn redundancy_analysis_aggregates_disconnected_regions_without_global_dense_rank() {
    let mut solver = ConstraintSolver::new();
    let a = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
    let b = solver.add_entity(GeometricEntity::Point(XYZ::new(1.0, 0.0, 0.0)));
    let c = solver.add_entity(GeometricEntity::Point(XYZ::new(10.0, 0.0, 0.0)));
    let d = solver.add_entity(GeometricEntity::Point(XYZ::new(11.0, 0.0, 0.0)));
    solver.fix_entity(a);
    solver.fix_entity(c);
    for constraint in [
        Constraint::Distance {
            entity_a: a,
            entity_b: b,
            distance: 3.0,
        },
        Constraint::Distance {
            entity_a: a,
            entity_b: b,
            distance: 3.0,
        },
        Constraint::Distance {
            entity_a: c,
            entity_b: d,
            distance: 2.0,
        },
    ] {
        solver.add_constraint(constraint).unwrap();
    }

    let regions = solver.constraint_regions();
    assert_eq!(regions.len(), 2);
    let analysis = solver.analyze_redundancy().unwrap();
    assert_eq!(analysis.rank, 2);
    assert_eq!(analysis.equation_count, 3);
    assert_eq!(analysis.independent_constraint_indices, vec![0, 2]);
    assert_eq!(analysis.redundant_constraint_indices, vec![1]);
    assert_eq!(analysis.remaining_dof, 4);
}

#[test]
fn state_preference_selects_nearest_solution_without_becoming_a_constraint() {
    let mut solver = ConstraintSolver::new();
    let a = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
    let b = solver.add_entity(GeometricEntity::Point(XYZ::new(2.0, 0.0, 0.0)));
    solver
        .add_constraint(Constraint::Coincident {
            point_a: a,
            point_b: b,
        })
        .unwrap();

    let result = solver.solve().unwrap();
    assert!(result.converged);
    assert!(result.residual <= SolverParams::default().tolerance);
    assert_eq!(result.dof_status, DOFStatus::UnderConstrained(3));
    assert_eq!(result.dof_analysis.status, result.dof_status);
    assert_eq!(result.dof_analysis.total_dof, 6);
    assert_eq!(result.dof_analysis.equation_count, 3);
    assert_eq!(result.dof_analysis.jacobian_rank, 3);
    assert_eq!(result.dof_analysis.remaining_dof, 3);
    let (GeometricEntity::Point(a), GeometricEntity::Point(b)) =
        (solver.get_entity(a).unwrap(), solver.get_entity(b).unwrap())
    else {
        panic!("重合测试实体必须保持点类型")
    };
    assert!((a.x - b.x).abs() <= SolverParams::default().tolerance);
    assert!((a.x - 1.0).abs() <= 1.0e-3);
    assert!((b.x - 1.0).abs() <= 1.0e-3);
}

#[test]
fn large_scale_distance_system_uses_geometry_parameter_scales() {
    let mut solver = ConstraintSolver::new();
    let anchor = solver.add_entity(GeometricEntity::Point(XYZ::new(-5_000.0, 3_000.0, 0.0)));
    let moving = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 2_000.0, 0.0)));
    solver.fix_entity(anchor);
    for constraint in [
        Constraint::Distance {
            entity_a: anchor,
            entity_b: moving,
            distance: 10_000.0,
        },
        Constraint::HorizontalPoints {
            point_a: anchor,
            point_b: moving,
        },
        Constraint::LockCoordinate {
            entity: moving,
            axis: crate::constraints::ConstraintAxis::Z,
            value: 0.0,
        },
    ] {
        solver.add_constraint(constraint).unwrap();
    }

    let result = solver.solve().unwrap();
    assert!(result.converged, "大尺度系统未收敛: {result:#?}");
    assert!(result.residual <= SolverParams::default().tolerance);
    let GeometricEntity::Point(point) = solver.get_entity(moving).unwrap() else {
        panic!("移动实体必须保持点类型")
    };
    assert!((point.x - 5_000.0).abs() <= 1.0e-3);
    assert!((point.y - 3_000.0).abs() <= 1.0e-3);
}

#[test]
fn circular_arc_control_constraints_follow_center_start_end_layout() {
    let mut solver = ConstraintSolver::new();
    let curve = solver.add_entity(GeometricEntity::Curve(ParametricCurve::CircularArc {
        center: XYZ::new(0.0, 0.0, 0.0),
        start: XYZ::new(2.0, 0.0, 0.0),
        end: XYZ::new(0.0, 2.0, 0.0),
        normal: XYZ::new(0.0, 0.0, 1.0),
        clockwise: false,
    }));
    for (control, value) in [
        (CurveControl::Center, XYZ::new(0.0, 0.0, 0.0)),
        (CurveControl::Start, XYZ::new(2.0, 0.0, 0.0)),
        (CurveControl::End, XYZ::new(0.0, 2.0, 0.0)),
    ] {
        let point = solver.add_entity(GeometricEntity::Point(value));
        solver
            .add_constraint(Constraint::CurveControlPoint {
                curve,
                control,
                point,
            })
            .unwrap();
    }

    let result = solver.solve().unwrap();
    assert!(result.converged, "圆弧控制布局求解失败: {result:#?}");
    assert!(result.residual <= SolverParams::default().tolerance);
}
