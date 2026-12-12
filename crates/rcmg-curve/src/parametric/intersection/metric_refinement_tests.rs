//! 原私有Newton端点回归迁至唯一公共精化，原几何断言保持。
use super::{ParametricCurve, planar_pair::Planar};
fn refine(
    a: &ParametricCurve,
    b: &ParametricCurve,
    ta: f32,
    tb: f32,
    tolerance: f32,
) -> Option<crate::IntersectionPoint<f32>> {
    crate::intersection::refine_from_seed(
        &Planar(a),
        &Planar(b),
        [a.domain(), b.domain()],
        [ta, tb],
        tolerance,
        32,
        false,
    )
    .unwrap()
}
use rcmg_core::XYZ;

fn line(start: [f32; 2], end: [f32; 2]) -> ParametricCurve {
    ParametricCurve::Line {
        start: XYZ::new(start[0], start[1], 0.0),
        end: XYZ::new(end[0], end[1], 0.0),
    }
}

#[test]
fn initial_near_endpoint_seed_is_clamped_before_early_convergence() {
    let horizontal = line([0.0, 0.0], [1.0, 0.0]);
    for (x, seed) in [(0.0, -5.0e-6), (1.0, 1.0 + 5.0e-6)] {
        let vertical = line([x, -1.0], [x, 1.0]);
        let hit = refine(&horizontal, &vertical, seed, 0.5, 1.0e-5).unwrap();
        assert_eq!(hit.t1, x);
        assert_eq!(hit.t2.unwrap(), 0.5);
        assert_eq!([hit.point.x, hit.point.y], [x, 0.0]);
        let swapped = refine(&vertical, &horizontal, 0.5, seed, 1.0e-5).unwrap();
        assert_eq!(swapped.t1, 0.5);
        assert_eq!(swapped.t2.unwrap(), x);
    }
}

#[test]
fn extrapolated_extension_hit_outside_native_domain_is_rejected() {
    let horizontal = line([0.0, 0.0], [1.0, 0.0]);
    for x in [-2.0, 3.0] {
        let vertical = line([x, -1.0], [x, 1.0]);
        assert!(refine(&horizontal, &vertical, x, 0.5, 1.0e-5).is_none());
        assert!(refine(&vertical, &horizontal, 0.5, x, 1.0e-5).is_none());
    }
}
