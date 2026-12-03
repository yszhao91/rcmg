//! 有理数最近点与原Metric候选边界；不复制公共段对算法。
use super::*;

fn point(v: [f32; 3]) -> XYZ<f32> {
    XYZ::new(v[0], v[1], v[2])
}
fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= f32::EPSILON * 16.0,
        "actual={actual:?}, expected={expected:?}"
    );
}
#[test]
fn constrained_endpoint_pair_uses_true_fraction_nine_fifths_not_independent_clamp_nine_fourths() {
    let (s, t, distance) = segment_closest(
        point([0., 0., 0.]),
        point([1., 0., 0.]),
        point([2., -1., 0.]),
        point([3., 1., 0.]),
    )
    .unwrap();
    // 固定第一端点x=1后，第二段(2+u,-1+2u)距离²=2-2u+5u²，极小u=1/5。
    assert_eq!(s, 1.);
    near(t, 1. / 5.);
    near(distance * distance, 9. / 5.);
    assert!((distance * distance - 9. / 4.).abs() > 0.4);
}
#[test]
fn swapped_and_reversed_unique_endpoint_pair_preserves_physical_distance() {
    let [a, b, c, d] = [[0., 0., 0.], [1., 0., 0.], [2., -1., 0.], [3., 1., 0.]].map(point);
    for (first, second, expected) in [
        ([a, b], [c, d], [1., 1. / 5.]),
        ([b, a], [c, d], [0., 1. / 5.]),
        ([a, b], [d, c], [1., 4. / 5.]),
        ([c, d], [a, b], [1. / 5., 1.]),
    ] {
        let (s, t, distance) = segment_closest(first[0], first[1], second[0], second[1]).unwrap();
        near(s, expected[0]);
        near(t, expected[1]);
        near(distance * distance, 9. / 5.);
    }
}
#[test]
fn old_short_segment_gate_and_three_dimensional_distance_remain_explicit() {
    let origin = point([0.; 3]);
    for end in [origin, point([1e-7, 0., 0.])] {
        assert!(segment_closest(origin, end, point([0., 1., 0.]), point([1., 1., 0.])).is_none());
    }
    let (s, t, distance) = segment_closest(
        origin,
        point([1., 0., 0.]),
        point([0.5, -1., 2.]),
        point([0.5, 1., 2.]),
    )
    .unwrap();
    assert_eq!((s, t, distance), (0.5, 0.5, 2.));
    let (_, _, distance) = segment_closest(
        origin,
        point([1e-5, 0., 0.]),
        point([0., 1., 0.]),
        point([1., 1., 0.]),
    )
    .unwrap();
    near(distance, 1.);
}
