//! 圆拉伸面积独立解析/一维Simpson oracle；保原容差，不提高递归预算。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

fn surface(direction: XYZ<f32>) -> SurfaceGeometry {
    SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc {
            center: XYZ::new(100_000., -200_000., 300_000.),
            normal: XYZ::new(0., 0., 1.),
            reference_direction: XYZ::new(1., 0., 0.),
            radius: 2.,
            start_angle: 0.,
            end_angle: core::f32::consts::TAU,
        },
        direction,
    }
}

#[test]
fn circular_extrusion_area_ignores_origin_and_converges_at_original_tolerance() {
    let span = core::f32::consts::TAU;
    let actual = integrate_triangle(
        &surface(XYZ::new(0., 0., 3.)),
        [[0., 0.], [span, 0.], [0., 1.]],
        1e-8,
        0,
        2,
    )
    .unwrap();
    let expected = f64::from(span) * 3.;
    assert!((actual - expected).abs() < 1e-10, "{actual} != {expected}");
}

#[test]
fn oblique_circular_extrusion_does_not_take_a_false_constant_metric_shortcut() {
    let span = 1.25_f32;
    let actual = integrate_triangle(
        &surface(XYZ::new(1., 0., 1.)),
        [[0., 0.], [span, 0.], [0., 1.]],
        1e-8,
        0,
        18,
    )
    .unwrap();
    // S_u=(-2sin(u),2cos(u),0), S_v=(1,0,1)：Jac=2sqrt(1+cos²u)。
    // 将三角域精确积分掉v，余下一维；独立复合Simpson不调用面积/微分Owner。
    let samples = 16384;
    let step = f64::from(span) / f64::from(samples);
    let f = |u: f64| 2. * (1. + u.cos().powi(2)).sqrt() * (1. - u / f64::from(span));
    let sum = f(0.)
        + f(f64::from(span))
        + (1..samples)
            .map(|i| f(f64::from(i) * step) * if i % 2 == 0 { 2. } else { 4. })
            .sum::<f64>();
    let expected = sum * step / 3.;
    assert!((actual - expected).abs() < 2e-8, "{actual} != {expected}");
}

#[test]
fn circular_extrusion_uses_one_analytic_derivative_owner_and_rejects_invalid_frames() {
    let frame = crate::exact_surface_differential::evaluate_surface_differential(
        &surface(XYZ::new(0., 0., 3.)),
        [0., 0.5],
        Default::default(),
    )
    .unwrap();
    assert_eq!(frame.derivative_u, XYZ::new(0., 2., 0.));
    assert_eq!(frame.derivative_v, XYZ::new(0., 0., 3.));
    assert_eq!(frame.normal, XYZ::new(1., 0., 0.));
    for direction in [XYZ::new(0., 0., 0.), XYZ::new(f32::NAN, 0., 1.)] {
        assert!(
            integrate_triangle(
                &surface(direction),
                [[0., 0.], [1., 0.], [0., 1.]],
                1e-8,
                0,
                18
            )
            .is_err()
        );
    }
    for bad_radius in [-1., 0., f32::NAN, f32::INFINITY] {
        let mut bad = surface(XYZ::new(0., 0., 3.));
        if let SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::CircularArc { radius, .. },
            ..
        } = &mut bad
        {
            *radius = bad_radius;
        }
        assert!(integrate_triangle(&bad, [[0., 0.], [1., 0.], [0., 1.]], 1e-8, 0, 18).is_err());
    }
}
