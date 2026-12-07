//! 旋向用例改编自iOverlay NearestVector测试；MIT许可及来源见本包NOTICE。
use rcmg_core::XY;
use rcmg_geometry::{AngularNearest2, AngularQueryError};
fn p(x: f64, y: f64) -> XY<f64> {
    XY::new(x, y)
}
#[test]
fn upstream_clockwise_and_counterclockwise_selection_cases() {
    for clockwise in [false, true] {
        let direction = if clockwise { -1. } else { 1. };
        let mut nearest =
            AngularNearest2::new(p(0., 0.), p(1., 0.), p(0., direction), 0, clockwise).unwrap();
        nearest.consider(p(-1., 0.), 1).unwrap();
        assert_eq!(*nearest.best_id(), 0);
        nearest.consider(p(1., direction), 2).unwrap();
        assert_eq!(*nearest.best_id(), 2);
        nearest.consider(p(1., -direction), 3).unwrap();
        assert_eq!(*nearest.best_id(), 2);
        nearest.consider(p(1., 0.), 4).unwrap();
        assert_eq!(*nearest.best_id(), 4);
        nearest.consider(p(2., 0.), 5).unwrap();
        assert_eq!(nearest.into_best(), 4);
    }
}
#[test]
fn exact_zero_angle_and_opposite_half_planes_keep_stable_ids() {
    let mut q = AngularNearest2::new(p(5., -3.), p(4., -3.), p(6., -3.), "opposite", true).unwrap();
    q.consider(p(5., -2.), "quarter").unwrap();
    assert_eq!(*q.best_id(), "quarter");
    q.consider(p(4., -3.), "same").unwrap();
    q.consider(p(3., -3.), "same-later").unwrap();
    assert_eq!(q.into_best(), "same");
}
#[test]
fn near_collinear_native_f64_directions_do_not_round_through_atan2() {
    let mut q = AngularNearest2::new(p(0., 0.), p(-1., 0.), p(-1., 1e-20), 0, true).unwrap();
    q.consider(p(-1., 2e-20), 1).unwrap();
    assert_eq!(*q.best_id(), 0);
    q.consider(p(-1., 0.5e-20), 2).unwrap();
    assert_eq!(q.into_best(), 2);
}
#[test]
fn invalid_input_preserves_the_previous_candidate() {
    assert!(matches!(
        AngularNearest2::new(p(0., 0.), p(0., 0.), p(1., 0.), 0, false),
        Err(AngularQueryError::InvalidRay)
    ));
    let mut q = AngularNearest2::new(p(0., 0.), p(1., 0.), p(0., 1.), 7, false).unwrap();
    assert_eq!(
        q.consider(p(f64::NAN, 1.), 8),
        Err(AngularQueryError::InvalidRay)
    );
    assert_eq!(*q.best_id(), 7);
}

#[test]
fn dense_direction_queries_match_an_independent_angle_oracle() {
    let points: Vec<_> = (0..64)
        .map(|i| {
            let angle = core::f64::consts::TAU * i as f64 / 64.;
            p(angle.cos(), angle.sin())
        })
        .collect();
    for clockwise in [false, true] {
        for reference in 0..64 {
            for stride in [3, 5, 11] {
                let candidates: Vec<_> = (0..12).map(|i| (i * stride + 7) % 64).collect();
                let angle = |id: usize| {
                    let a = points[id].y.atan2(points[id].x);
                    let b = points[reference].y.atan2(points[reference].x);
                    (if clockwise { b - a } else { a - b }).rem_euclid(core::f64::consts::TAU)
                };
                let expected = *candidates
                    .iter()
                    .min_by(|a, b| angle(**a).total_cmp(&angle(**b)))
                    .unwrap();
                let mut q = AngularNearest2::new(
                    p(0., 0.),
                    points[reference],
                    points[candidates[0]],
                    candidates[0],
                    clockwise,
                )
                .unwrap();
                for &id in &candidates[1..] {
                    q.consider(points[id], id).unwrap();
                }
                assert_eq!(
                    q.into_best(),
                    expected,
                    "reference={reference}, cw={clockwise}"
                );
            }
        }
    }
}
