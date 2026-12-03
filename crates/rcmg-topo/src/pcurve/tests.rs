use crate::{PCurveError, ParametricCurve2D};

mod line_validation;

#[test]
fn finite_parameter_curves_snap_only_ulp_scale_endpoint_drift() {
    let curve = ParametricCurve2D::Nurbs {
        degree: 1,
        control_points: vec![[0.0, 0.0], [1.0, 0.0]],
        weights: vec![1.0, 1.0],
        knots: vec![15.6368, 15.6368, 168.5625, 168.5625],
    };

    let point = curve
        .evaluate(15.636795)
        .expect("少数 ULP 的端点漂移应吸附到有限原生域");
    assert_eq!(point, [0.0, 0.0]);
    assert_eq!(
        curve.evaluate(15.63),
        Err(PCurveError::ParameterOutOfDomain)
    );
}
