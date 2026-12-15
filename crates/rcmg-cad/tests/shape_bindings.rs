//! 曲线形状绑定的稀疏布局、独立驱动、固定边界和非法输入。
use rcmg_cad::constraints::{
    Constraint as C, ConstraintSolver, CurveParameter, EntityId, GeometricEntity as E,
};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve as Curve;

fn scalar(value: f32) -> E {
    E::Parameter(CurveParameter {
        value,
        minimum: 0.01,
        maximum: 10.,
        periodic: false,
    })
}
fn spline() -> E {
    E::Curve(Curve::BSpline {
        degree: 2,
        control_points: vec![XYZ::ZERO, XYZ::X, XYZ::Y],
        weights: vec![1., 0.7, 1.],
        knots: vec![0., 0., 0., 1., 1., 1.],
        closed: false,
    })
}
#[test]
fn separate_weights_preserve_unselected_poles_and_follow_entity_remap() {
    let mut s = ConstraintSolver::new();
    let isolated = s.add_entity(E::Point(XYZ::Z));
    let curve = s.add_entity(spline());
    let right = s.add_entity(scalar(2.));
    let left = s.add_entity(scalar(0.4));
    for id in [left, right] {
        s.fix_entity(id);
    }
    for (i, p) in [(2, right), (0, left), (2, right)] {
        let relation = C::CurveWeight {
            curve,
            index: i,
            parameter: p,
        };
        s.add_constraint(relation).unwrap();
    }
    assert_eq!(s.shape_columns_with(None), 2);
    assert!(s.solve().unwrap().converged);
    let e = s.get_entity(curve).unwrap();
    for (i, w) in [0.4, 0.7, 2.].into_iter().enumerate() {
        assert!((e.curve_weight(i).unwrap() - w).abs() < 1e-4);
    }
    assert_eq!(
        s.get_entity(isolated).unwrap().to_params(),
        vec![0., 0., 1.]
    );
}
#[test]
fn fixed_curve_recovers_parameter_and_rejects_invalid_indices() {
    let mut s = ConstraintSolver::new();
    let curve = s.add_entity(spline());
    s.fix_entity(curve);
    let parameter = s.add_entity(scalar(1.));
    for (id, i) in [(curve, 3), (EntityId(usize::MAX), 1), (parameter, 0)] {
        assert!(
            s.add_constraint(C::CurveWeight {
                curve: id,
                index: i,
                parameter
            })
            .is_err()
        );
    }
    s.add_constraint(C::CurveWeight {
        curve,
        index: 1,
        parameter,
    })
    .unwrap();
    assert_eq!(s.shape_columns_with(None), 0);
    assert!(s.solve().unwrap().converged);
    assert!((s.get_entity(parameter).unwrap().to_params()[0] - 0.7).abs() < 1e-5);
}
#[test]
fn direct_arc_and_circle_follow_axis_even_when_axis_length_is_not_one() {
    for e in [
        E::Circle {
            center: XYZ::ZERO,
            radius: 2.,
            normal: XYZ::Z,
        },
        E::Arc {
            center: XYZ::ZERO,
            radius: 2.,
            start_angle: 0.,
            end_angle: 1.,
            normal: XYZ::Z,
        },
        E::Curve(Curve::CircularArc {
            center: XYZ::ZERO,
            start: XYZ::X,
            end: XYZ::Y,
            clockwise: false,
            normal: XYZ::Z,
        }),
    ] {
        let mut s = ConstraintSolver::new();
        let entity = s.add_entity(e);
        let axis = s.add_entity(E::Line {
            start: XYZ::X,
            end: XYZ::X - XYZ::Z * 3.,
        });
        s.fix_entity(axis);
        s.add_constraint(C::NormalAxis { entity, axis }).unwrap();
        assert_eq!(s.shape_columns_with(None), 3);
        assert!(s.solve().unwrap().converged);
        let n = s.get_entity(entity).unwrap().curve_normal().unwrap();
        assert!((n + XYZ::Z).length() < 1e-5);
    }
}
#[cfg(feature = "std")]
#[test]
fn shape_columns_participate_in_mcp_request_limit() {
    use rcmg_cad::constraints::ConstraintSystem;
    let mut entities = vec![spline(), scalar(1.)];
    // 9 + 1 + 124×3 + 2 = 384；第一个权重绑定再激活一个标量。
    entities.extend((0..124).map(|_| E::Point(XYZ::X)));
    entities.extend([scalar(1.), scalar(1.)]);
    let request = ConstraintSystem {
        entities,
        fixed: vec![],
        constraints: vec![C::CurveWeight {
            curve: EntityId(0),
            index: 0,
            parameter: EntityId(1),
        }],
    };
    assert!(request.solve().err().unwrap().contains("384"));
}
