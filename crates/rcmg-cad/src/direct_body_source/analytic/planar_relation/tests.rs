use super::*;

fn plane() -> PlaneSurface<f32> {
    PlaneSurface {
        origin: XYZ::ZERO,
        u_axis: XYZ::new(1., 0., 0.),
        v_axis: XYZ::new(0., 1., 0.),
    }
}
fn circle(center: XYZ<f32>, normal: XYZ<f32>, reference: XYZ<f32>) -> CurveGeometry {
    CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction: reference,
        radius: 1.,
        start_angle: 0.,
        end_angle: core::f32::consts::TAU,
    }
}

#[test]
fn whole_circle_certificate_accepts_native_exact_projection_and_rejects_three_point_false_proof() {
    let tolerance = 1. / 1024.;
    let range = (0., core::f32::consts::TAU);
    let exact = circle(XYZ::ZERO, XYZ::new(0., 0., 1.), XYZ::new(1., 0., 0.));
    let p = crate::exact_planar_pcurve::project_planar_curve(&exact, range, plane(), tolerance)
        .unwrap();
    certify(&exact, plane(), &p, tolerance).unwrap();

    // e=tol/2。中心和两正轴点均在容差内，但负对角方向残差约e*(1+sqrt(2))>tol。
    // 原三点投影入口确实接受；整圆系数盒必须拒绝，不能把原入口成功当完整证书。
    let e = tolerance / 2.;
    let tilted = circle(
        XYZ::new(0., 0., e),
        XYZ::new(e, e, 1.),
        XYZ::new(1., 0., -e),
    );
    let projected =
        crate::exact_planar_pcurve::project_planar_curve(&tilted, range, plane(), tolerance)
            .unwrap();
    assert!(certify(&tilted, plane(), &projected, tolerance).is_err());
}

#[test]
fn coefficient_certificate_never_treats_uncertain_or_nonfinite_as_within() {
    let curve = circle(XYZ::ZERO, XYZ::new(0., 0., 1.), XYZ::new(1., 0., 0.));
    let shifted = |x| ParametricCurve2D::EllipseArc {
        center: [x, 0.],
        axis_u: [1., 0.],
        axis_v: [0., 1.],
    };
    certify(&curve, plane(), &shifted(0.), 1e-5).unwrap();
    assert!(certify(&curve, plane(), &shifted(1e-5), 1e-5).is_err());
    assert!(certify(&curve, plane(), &shifted(f32::NAN), 1e-5).is_err());
    assert!(certify(&curve, plane(), &shifted(0.), f32::INFINITY).is_err());
}
