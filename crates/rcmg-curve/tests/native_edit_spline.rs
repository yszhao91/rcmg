//! 节点身份、非单位原生域与齐次分割范围，不以作者epsilon合并节点。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
fn check(c: &ParametricCurve<f64>, at: f64) {
    let (a, b) = c.split_at(at).unwrap();
    assert!(a.is_valid() && b.is_valid());
    let (start, end) = c.domain();
    for (piece, l, h) in [(&a, start, at), (&b, at, end)] {
        assert_eq!(piece.domain(), (l, h));
        for i in 1..64 {
            let t = l + (h - l) * i as f64 / 64.0;
            let p = c.point_at(t);
            let q = piece.point_at(t);
            for (x, y) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                assert!(
                    (x - y).abs() <= 1e-12 * x.abs().max(1.0),
                    "at={at}, t={t}, p={p:?}, q={q:?}"
                );
            }
        }
    }
}
#[test]
fn repeated_and_nearby_distinct_knots_keep_their_actual_identity() {
    for knots in [
        vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.5, 0.5 + 1e-10, 1.0, 1.0, 1.0],
    ] {
        let count = knots.len() - 3;
        let c = ParametricCurve::BSpline {
            degree: 2,
            control_points: (0..count)
                .map(|i| XYZ::new(i as f64, ((i * 3) % 5) as f64, 0.0))
                .collect(),
            weights: (0..count).map(|i| 1.0 + i as f64).collect(),
            knots,
            closed: false,
        };
        for t in [0.25, 0.5, 0.5 + 5e-11, 0.75] {
            check(&c, t);
        }
    }
}
#[test]
fn full_multiplicity_preserves_discontinuous_left_and_right_limits() {
    let c = ParametricCurve::BSpline {
        degree: 1,
        control_points: vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(3.0, 0.0, 0.0),
            XYZ::new(4.0, 0.0, 0.0),
        ],
        weights: vec![1.0; 4],
        knots: vec![0.0, 0.0, 0.5, 0.5, 1.0, 1.0],
        closed: false,
    };
    let (a, b) = c.split_at(0.5).unwrap();
    assert_eq!(a.point_at(0.5).x, 1.0);
    assert_eq!(b.point_at(0.5).x, 3.0);
    check(&c, 0.5);
}
#[test]
fn unclamped_knots_and_sub_f32_native_spans_are_not_clamped_or_widened() {
    for (origin, scale) in [(0.0, 1.0), (0.0, 1e-12), (2.0, 1e-10)] {
        let c = ParametricCurve::BSpline {
            degree: 2,
            control_points: vec![
                XYZ::ZERO,
                XYZ::new(1.0, 3.0, 0.0),
                XYZ::new(2.0, -1.0, 0.0),
                XYZ::new(3.0, 1.0, 0.0),
            ],
            weights: vec![1.0, 2.0, 0.5, 1.0],
            knots: (0..7).map(|i| origin + i as f64 * scale).collect(),
            closed: false,
        };
        check(&c, origin + 2.3 * scale);
        check(&c, origin + 3.5 * scale);
    }
}
#[test]
fn local_homogeneous_origin_avoids_large_world_times_weight_overflow() {
    let c = ParametricCurve::BSpline {
        degree: 2,
        control_points: vec![
            XYZ::new(1e200, 0.0, 0.0),
            XYZ::new(1e200 + 1e185, 1.0, 0.0),
            XYZ::new(1e200 + 2e185, 0.0, 0.0),
        ],
        weights: vec![1e200, 2e200, 3e200],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        closed: false,
    };
    check(&c, 0.37);
}
#[test]
fn f32_and_f64_share_the_original_kernel_for_regular_inputs() {
    let c = ParametricCurve::BSpline {
        degree: 2,
        control_points: vec![XYZ::ZERO, XYZ::new(1.0, 3.0, 0.0), XYZ::new(2.0, 0.0, 0.0)],
        weights: vec![1.0, 2.0, 1.0],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        closed: false,
    };
    let c32 = c.map_scalar(|x| *x as f32);
    let (a, b) = c32.split_at(0.25).unwrap();
    let (x, y) = c.split_at(0.25).unwrap();
    for (p, q) in [(&a, &x), (&b, &y)] {
        let (l, h) = p.domain();
        for i in 0..=16 {
            let t = l + (h - l) * i as f32 / 16.0;
            let p = p.point_at(t);
            let q = q.point_at(t as f64);
            assert!((p.x as f64 - q.x).abs() < 1e-6);
            assert!((p.y as f64 - q.y).abs() < 1e-6);
        }
    }
}
