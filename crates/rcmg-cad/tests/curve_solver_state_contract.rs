//! CAD策略只消费原Curve；保优化布局、固定元数据与数学准入分离。
use rcmg_cad::constraints::{CurveSolverState, GeometricEntity};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

#[test]
fn solver_scale_does_not_redefine_mathematical_curve_domain() {
    let curve = ParametricCurve::Line {
        start: XYZ::ZERO,
        end: XYZ::new(1.0e-9, 0.0, 0.0),
    };
    assert!(curve.is_valid());
    assert!(!curve.is_solver_valid());
    assert!(!GeometricEntity::Curve(curve).is_valid());
}

#[test]
fn optimization_roundtrip_keeps_fixed_normal_direction_and_original_variable_order() {
    let normal = XYZ::new(0.0, 0.0, -1.0);
    let mut curve = ParametricCurve::CircularArc {
        center: XYZ::new(1.0, 2.0, 3.0),
        start: XYZ::new(4.0, 5.0, 6.0),
        end: XYZ::new(7.0, 8.0, 9.0),
        normal,
        clockwise: true,
    };
    assert_eq!(curve.dof_count(), 9);
    assert_eq!(
        curve.to_params(),
        vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]
    );
    let values = vec![11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0];
    curve.apply_solver_params(&values);
    assert_eq!(curve.to_params(), values);
    assert!(matches!(curve,ParametricCurve::CircularArc{normal:n,clockwise:true,..} if n==normal));
}
