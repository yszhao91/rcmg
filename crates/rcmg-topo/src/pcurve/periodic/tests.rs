use crate::{CurveGeometry, ParametricCurve2D, evaluate_curve};
use rcmg_core::XYZ;

#[test]
fn wide_parameter_bounds_shrink_between_adjacent_f32_parameters_without_changing_period() {
    let low = 6.0_f64 + 1e-12;
    let high = low + 1e-12;
    let intervals = super::parameter_intervals_f64((low, high)).unwrap();
    assert_eq!(intervals, [Some((low, high)), None]);
    assert_eq!(low as f32, high as f32);
    let period = f64::from(core::f32::consts::TAU);
    assert_eq!(super::parameter_f64(period), 0.0);
    let seam = super::parameter_intervals_f64((-1e-12, 1e-12)).unwrap();
    for value in [-1e-12, 0.0, 1e-12] {
        let point = super::parameter_f64(value);
        assert!(
            seam.into_iter()
                .flatten()
                .any(|(a, b)| a <= point && point <= b)
        );
    }
    assert_eq!(seam.iter().flatten().count(), 2);
    assert!(super::parameter_intervals_f64((f64::NAN, 0.0)).is_none());
    assert!(super::parameter_intervals_f64((period * 2_097_152.0, period * 2_097_153.0)).is_none());
}

fn interval_contains(domains: [Option<(f64, f64)>; 2], point: f32) -> bool {
    domains
        .into_iter()
        .flatten()
        .any(|(low, high)| low <= f64::from(point) && f64::from(point) <= high)
}

#[test]
fn periodic_interval_preserves_zero_negative_zero_and_tiny_negative_remainder() {
    for parameter in [0., -0., -f32::from_bits(1), core::f32::consts::TAU] {
        let bounds = super::parameter_intervals((parameter, parameter)).unwrap();
        assert!(
            interval_contains(bounds, super::parameter(parameter)),
            "{parameter:?} {bounds:?}"
        );
    }
    let bounds = super::parameter_intervals((-f32::from_bits(1), 0.)).unwrap();
    assert!(interval_contains(bounds, core::f32::consts::TAU));
    assert!(interval_contains(bounds, 0.));
    assert_eq!(bounds.iter().flatten().count(), 2);
}

#[test]
fn periodic_interval_covers_both_sides_of_seam_in_either_direction() {
    let period = core::f32::consts::TAU;
    for (low, high) in [
        (-0.125, 0.125),
        (period - 0.125, period + 0.125),
        (-period - 0.125, -period + 0.125),
    ] {
        let bounds = super::parameter_intervals((low, high)).unwrap();
        assert_eq!(bounds, super::parameter_intervals((high, low)).unwrap());
        for input in [low, high, (low + high) * 0.5] {
            assert!(
                interval_contains(bounds, super::parameter(input)),
                "{input:?} {bounds:?}"
            );
        }
        assert!(interval_contains(bounds, 0.));
        assert!(interval_contains(bounds, period));
    }
}

#[test]
fn periodic_interval_nonfinite_or_over_budget_remains_unknown() {
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(super::parameter_intervals((invalid, 0.)).is_none());
        assert!(super::parameter_intervals((0., invalid)).is_none());
    }
    let beyond = core::f32::consts::TAU * 2_097_152.;
    assert!(super::parameter_intervals((beyond, beyond + 1.)).is_none());
    assert!(super::parameter_intervals((-beyond, 0.)).is_none());
}

#[test]
fn circle_3d_and_pcurve_share_exact_periodic_seam_at_large_radii() {
    for radius in [1., 100., 1000.] {
        let center = XYZ::new(32., -16., 8.);
        let curve = CurveGeometry::CircularArc {
            center,
            normal: XYZ::new(1., 0., 0.),
            reference_direction: XYZ::new(0., 1., 0.),
            radius,
            start_angle: 0.,
            end_angle: core::f32::consts::TAU,
        };
        let uv = ParametricCurve2D::EllipseArc {
            center: [0.; 2],
            axis_u: [radius, 0.],
            axis_v: [0., radius],
        };
        for multiple in [-2., -1., 0., 1., 2.] {
            let angle = core::f32::consts::TAU * multiple;
            assert_eq!(
                evaluate_curve(&curve, angle),
                center + XYZ::new(0., radius, 0.)
            );
            assert_eq!(uv.evaluate(angle).unwrap(), [radius, 0.]);
        }
        let trimmed = [-0.5_f32, 0.125, 1., 3., 6.];
        for angle in trimmed {
            let q = uv.evaluate(angle).unwrap();
            assert_eq!(
                evaluate_curve(&curve, angle),
                center + XYZ::new(0., q[0], q[1])
            );
        }
    }
}

#[test]
fn positive_first_period_interior_retains_original_circular_arc_bits() {
    let center = XYZ::new(2., -4., 8.);
    let reference = XYZ::new(1., 1., 0.);
    let normal = XYZ::new(0., 0., 1.);
    // 独立保留旧公开求值合同的原算序；不是新的生产备用算法。
    let x = reference / reference.length();
    let n = normal / normal.length();
    let y0 = n.cross(x);
    let y = y0 / y0.length();
    for radius in [1., 100., 1000.] {
        let curve = CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction: reference,
            radius,
            start_angle: 0.,
            end_angle: core::f32::consts::TAU,
        };
        for angle in [0.125_f32, 0.5, 1., 3., 6.] {
            let old = center + x * (radius * angle.cos()) + y * (radius * angle.sin());
            let actual = evaluate_curve(&curve, angle);
            assert_eq!(
                [actual.x, actual.y, actual.z].map(f32::to_bits),
                [old.x, old.y, old.z].map(f32::to_bits)
            );
        }
    }
}

#[test]
fn positive_first_period_singletons_keep_exact_identity_parameter_bounds() {
    // 原生rem_euclid在[0,TAU)是恒等映射；单点不能被无依据扩大成相邻f32角度。
    // 半径较大且几何容差小于该额外角度对应弧长时，额外膨胀会阻止求交覆盖收敛。
    for value in [
        0.,
        f32::from_bits(1),
        0.125,
        3.,
        6.,
        core::f32::consts::TAU.next_down(),
    ] {
        assert_eq!(value.rem_euclid(core::f32::consts::TAU), value);
        assert_eq!(
            super::parameter_intervals((value, value)),
            Some([Some((f64::from(value), f64::from(value))), None])
        );
    }
}
