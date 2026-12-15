//! 原生域负控及大速度曲率回归。
use rcmg_cad::constraints::{Constraint, ConstraintSolver, CurveParameter, GeometricEntity as E};
use rcmg_core::XYZ;
use rcmg_curve::{CurveJet, ParametricCurve};

#[test]
fn foreign_domains_cannot_create_false_endpoint_contacts() {
    let mut solver = ConstraintSolver::new();
    let arc = ParametricCurve::CircularArc {
        center: XYZ::ZERO,
        start: XYZ::X,
        end: XYZ::Y,
        normal: XYZ::Z,
        clockwise: false,
    };
    let native = CurveParameter::for_curve(&arc, 0.25).unwrap();
    let curve = solver.add_entity(E::Curve(arc));
    let point = solver.add_entity(E::Point(XYZ::Y));
    for p in [
        CurveParameter {
            minimum: 2.,
            maximum: 3.,
            value: 2.2,
            ..native
        },
        CurveParameter {
            periodic: true,
            ..native
        },
    ] {
        let parameter = solver.add_entity(E::Parameter(p));
        assert!(
            solver
                .add_constraint(Constraint::PointOnCurve {
                    point,
                    curve,
                    parameter
                })
                .is_err()
        );
        assert_eq!(solver.constraint_count(), 0);
    }
    let parameter = solver.add_entity(E::Parameter(CurveParameter {
        maximum: 0.5,
        ..native
    }));
    solver
        .add_constraint(Constraint::PointOnCurve {
            point,
            curve,
            parameter,
        })
        .unwrap();
}

#[test]
fn curvature_of_unit_circle_does_not_depend_on_parameter_speed() {
    for speed in [1e-12f32, 1., -1e12] {
        let jet = CurveJet {
            point: XYZ::X,
            first: XYZ::Y * speed,
            second: XYZ::X * (-speed * speed),
        };
        let (t, k) = jet.differential_frame().unwrap();
        assert!((t.y - speed.signum()).abs() < 1e-5 && (k.x + 1.).abs() < 1e-5);
    }
    let singular = CurveJet::<f32> {
        point: XYZ::ZERO,
        first: XYZ::ZERO,
        second: XYZ::X,
    };
    assert!(singular.differential_frame().is_none());
}
