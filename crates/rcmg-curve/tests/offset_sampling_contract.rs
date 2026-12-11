//! 原生参数、数值域、资源与几何的独立合同，不以输出非空自证。
use rcmg_core::{XYZ, reduction::norm};
use rcmg_curve::{
    Curve, OffsetDirection, OffsetError, OffsetOptions, OffsetSampling, sample_offset_curve,
};
use std::cell::Cell;
struct Line {
    range: (f64, f64),
    calls: Cell<usize>,
}
impl Curve<f64> for Line {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        assert!(t >= self.range.0.min(self.range.1) && t <= self.range.0.max(self.range.1));
        self.calls.set(self.calls.get() + 1);
        XYZ::new(t, 0., 0.)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        assert!(t >= self.range.0.min(self.range.1) && t <= self.range.0.max(self.range.1));
        XYZ::X
    }
    fn parameter_range(&self) -> (f64, f64) {
        self.range
    }
}
fn options(tol: f64) -> OffsetOptions<f64> {
    OffsetOptions {
        sampling: OffsetSampling::Adaptive {
            chord_tolerance: tol,
            initial_segments: 4,
            max_depth: 24,
        },
        max_output_points: 8192,
        max_evaluations: 32768,
    }
}
fn direction() -> OffsetDirection<f64> {
    OffsetDirection::CrossTangent(XYZ::Z)
}
#[test]
fn uniform_reverse_and_overflowing_domain_span_preserve_exact_endpoints() {
    for range in [(7., -3.), (-1e308, 1e308)] {
        let c = Line {
            range,
            calls: Cell::new(0),
        };
        let result = sample_offset_curve(
            &c,
            |_| 0.25,
            direction(),
            OffsetOptions {
                sampling: OffsetSampling::Uniform { points: 3 },
                max_output_points: 3,
                max_evaluations: 3,
            },
            |_| true,
        )
        .unwrap();
        assert_eq!(result.parameters[0], range.0);
        assert_eq!(result.parameters[2], range.1);
        assert_eq!(result.parameters[1], (range.0 / 2. + range.1 / 2.));
        assert_eq!(result.evaluations, 3);
        assert_eq!(c.calls.get(), 3);
        for p in result.points {
            assert_eq!(p.y, 0.25);
            assert!(p.x.is_finite());
        }
    }
}
#[test]
fn formerly_stalled_large_parameter_stops_without_hanging_or_out_of_domain_calls() {
    let a = 1e20_f64;
    let c = Line {
        range: (a, f64::from_bits(a.to_bits() + 1)),
        calls: Cell::new(0),
    };
    let mut opts = options(1e-3);
    opts.sampling = OffsetSampling::Adaptive {
        chord_tolerance: 1e-3,
        initial_segments: 1,
        max_depth: 24,
    };
    assert_eq!(
        sample_offset_curve(&c, |_| 1., direction(), opts, |_| true).unwrap_err(),
        OffsetError::NumericResolution
    );
    assert!(c.calls.get() <= 3);
}
struct Circle {
    scale: f64,
}
impl Curve<f64> for Circle {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        assert!((0.0..=core::f64::consts::TAU).contains(&t));
        XYZ::new(t.cos() * self.scale, t.sin() * self.scale, 0.)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        assert!((0.0..=core::f64::consts::TAU).contains(&t));
        XYZ::new(-t.sin(), t.cos(), 0.)
    }
    fn parameter_range(&self) -> (f64, f64) {
        (0., core::f64::consts::TAU)
    }
}
#[test]
fn adaptive_circle_respects_analytic_radius_sagitta_and_native_f64_scale() {
    for scale in [1e-200, 1., 1e200] {
        let c = Circle { scale };
        let tol = 1e-4 * scale;
        let result =
            sample_offset_curve(&c, |_| 0.2 * scale, direction(), options(tol), |_| true).unwrap();
        for p in &result.points {
            assert!(
                (norm([p.x / scale, p.y / scale, p.z / scale].into_iter()) - 0.8).abs() < 1e-13
            );
        }
        for window in result.parameters.windows(2) {
            let sagitta = 0.8 * scale * 2. * ((window[1] - window[0]) / 4.).sin().powi(2);
            assert!(sagitta <= tol * (1. + 1e-10));
        }
        assert!(result.max_sampled_deviation.unwrap() <= tol);
    }
    let c = Circle { scale: 1. };
    let a = sample_offset_curve(&c, |_| 0.2, direction(), options(0.01), |_| true).unwrap();
    let b = sample_offset_curve(&c, |_| 0.2, direction(), options(1e-4), |_| true).unwrap();
    assert!(b.points.len() > a.points.len());
    assert!(b.evaluations > a.evaluations);
}
#[test]
fn cumulative_budgets_depth_and_cancel_never_publish_partial_success() {
    let c = Circle { scale: 1. };
    let base = options(1e-5);
    let mut opts = base;
    opts.max_output_points = 5;
    assert_eq!(
        sample_offset_curve(&c, |_| 0.2, direction(), opts, |_| true).unwrap_err(),
        OffsetError::PointBudget
    );
    opts = base;
    opts.max_evaluations = 5;
    assert_eq!(
        sample_offset_curve(&c, |_| 0.2, direction(), opts, |_| true).unwrap_err(),
        OffsetError::EvaluationBudget
    );
    opts = base;
    opts.sampling = OffsetSampling::Adaptive {
        chord_tolerance: 1e-5,
        initial_segments: 4,
        max_depth: 0,
    };
    assert_eq!(
        sample_offset_curve(&c, |_| 0.2, direction(), opts, |_| true).unwrap_err(),
        OffsetError::DepthLimit
    );
    let seen = Cell::new(0);
    assert_eq!(
        sample_offset_curve(
            &c,
            |_| 0.2,
            direction(),
            base,
            |n| {
                seen.set(n);
                n < 3
            }
        )
        .unwrap_err(),
        OffsetError::Cancelled
    );
    assert_eq!(seen.get(), 3);
}
#[test]
fn zero_offset_parallel_reference_and_nonfinite_values_have_explicit_results() {
    let c = Line {
        range: (0., 1.),
        calls: Cell::new(0),
    };
    let opts = OffsetOptions {
        sampling: OffsetSampling::Uniform { points: 3 },
        max_output_points: 3,
        max_evaluations: 3,
    };
    let parallel = OffsetDirection::ProjectedReference(XYZ::X);
    assert_eq!(
        sample_offset_curve(&c, |_| 0.2, parallel, opts, |_| true).unwrap_err(),
        OffsetError::InvalidDirection
    );
    let zero = sample_offset_curve(&c, |_| 0., parallel, opts, |_| true).unwrap();
    for (p, t) in zero.points.iter().zip(zero.parameters) {
        assert_eq!(p.x, t);
        assert_eq!(p.y, 0.);
    }
    for bad in [f64::NAN, f64::INFINITY] {
        assert_eq!(
            sample_offset_curve(&c, |_| bad, direction(), opts, |_| true).unwrap_err(),
            OffsetError::InvalidSample
        );
    }
    for bad in [0., -1., f64::NAN] {
        assert_eq!(
            sample_offset_curve(&c, |_| 1., direction(), options(bad), |_| true).unwrap_err(),
            OffsetError::InvalidOptions
        );
    }
    let c = Line {
        range: (0., 0.),
        calls: Cell::new(0),
    };
    assert_eq!(
        sample_offset_curve(&c, |_| 1., direction(), opts, |_| true).unwrap_err(),
        OffsetError::InvalidDomain
    );
    assert_eq!(c.calls.get(), 0);
}

struct Fold;
impl Curve<f64> for Fold {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        XYZ::new(t * t, 0., 0.)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        if t == 0. {
            XYZ::new(f64::NAN, 0., 0.)
        } else {
            XYZ::new(t.signum(), 0., 0.)
        }
    }
    fn parameter_range(&self) -> (f64, f64) {
        (-1., 1.)
    }
}
#[test]
fn zero_distance_keeps_stationary_points_without_asking_for_a_tangent() {
    let opts = OffsetOptions {
        sampling: OffsetSampling::Uniform { points: 3 },
        max_output_points: 3,
        max_evaluations: 3,
    };
    let result = sample_offset_curve(&Fold, |_| 0., direction(), opts, |_| true).unwrap();
    assert_eq!(result.points, vec![XYZ::X, XYZ::ZERO, XYZ::X]);
    assert_eq!(
        sample_offset_curve(&Fold, |_| 0.2, direction(), opts, |_| true).unwrap_err(),
        OffsetError::InvalidSample
    );
}

#[test]
fn direction_is_dimensionless_and_independent_of_its_representable_scale() {
    let c = Line {
        range: (0., 1.),
        calls: Cell::new(0),
    };
    let opts = OffsetOptions {
        sampling: OffsetSampling::Uniform { points: 2 },
        max_output_points: 2,
        max_evaluations: 2,
    };
    for scale in [f64::MIN_POSITIVE, f64::MAX] {
        let dir = OffsetDirection::CrossTangent(XYZ::new(0., scale, scale));
        let out = sample_offset_curve(&c, |_| 0.5, dir, opts, |_| true).unwrap();
        for p in out.points {
            assert!((p.y - 0.5 / core::f64::consts::SQRT_2).abs() < 1e-14);
            assert!((p.z + 0.5 / core::f64::consts::SQRT_2).abs() < 1e-14);
        }
    }
}

#[test]
fn variable_offset_seed_65535_retains_between_probe_deviation_budget() {
    use rcmg_curve::ParametricCurve;
    use rcmg_geometry::segment_pair::closest_segment_pair;
    let c = [
        XYZ::new(-0.726878417045292, 0.012047217440058102, 0.),
        XYZ::new(-0.39936281074595903, 0.8755890731685182, 0.),
        XYZ::new(0.3751489266109948, -0.8772023978035702, 0.),
        XYZ::new(0.6965699251962199, -0.027931281483714474, 0.),
    ];
    let base = -0.17761278890666826;
    let change = 0.25660361812229765;
    let tol = 0.0007969591813832673;
    let curve = ParametricCurve::BSpline {
        degree: 3,
        control_points: c.to_vec(),
        knots: vec![0., 0., 0., 0., 1., 1., 1., 1.],
        weights: vec![1.; 4],
        closed: false,
    };
    let output = sample_offset_curve(
        &curve,
        |t| base + change * t,
        direction(),
        options(tol),
        |_| true,
    )
    .unwrap();
    for i in 1..output.parameters.len() {
        for k in 1..32 {
            let t = output.parameters[i - 1]
                + (output.parameters[i] - output.parameters[i - 1]) * k as f64 / 32.;
            let u = 1. - t;
            let point = c[0] * (u * u * u)
                + c[1] * (3. * u * u * t)
                + c[2] * (3. * u * t * t)
                + c[3] * (t * t * t);
            let derivative = (c[1] - c[0]) * (3. * u * u)
                + (c[2] - c[1]) * (6. * u * t)
                + (c[3] - c[2]) * (3. * t * t);
            let normal = XYZ::new(-derivative.y, derivative.x, 0.).normalize();
            let expected = point + normal * (base + change * t);
            let pair =
                closest_segment_pair(expected, expected, output.points[i - 1], output.points[i]);
            assert!(
                norm(
                    [
                        pair.points[0].x - pair.points[1].x,
                        pair.points[0].y - pair.points[1].y,
                        pair.points[0].z - pair.points[1].z
                    ]
                    .into_iter()
                ) <= tol
            );
        }
    }
}
