//! 两个真实Metric采样消费者：不同曲线求交与非邻分支自交，不改精化/残差合同。
use super::*;
use alloc::vec;

fn point(x: f32, y: f32, z: f32) -> XYZ<f32> {
    XYZ::new(x, y, z)
}
fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= f32::EPSILON * 32.,
        "actual={actual:?}, expected={expected:?}"
    );
}
fn bezier(a: [f32; 3], b: [f32; 3]) -> ParametricCurve {
    ParametricCurve::Bezier {
        control_points: vec![point(a[0], a[1], a[2]), point(b[0], b[1], b[2])],
    }
}
#[test]
fn sampled_curve_pair_returns_one_real_crossing_and_no_parallel_fake_hit() {
    // 两条Bezier均经真实采样/closest seed分支，不触Line-Line解析捷径。
    let first = bezier([-1., -1., 0.], [1., 1., 0.]);
    let second = bezier([-1., 1., 0.], [1., -1., 0.]);
    for (a, b) in [(&first, &second), (&second, &first)] {
        let hits = a.intersections_with(b, 1e-5).unwrap().intersections;
        assert_eq!(hits.len(), 1, "{hits:?}");
        let h = hits[0];
        near(h.t1, 0.5);
        near(h.t2.unwrap(), 0.5);
        near(h.point.x, 0.);
        near(h.point.y, 0.);
        near(h.point.z, 0.);
        assert_eq!(h.intersection_type, crate::IntersectionType::Transversal);
        assert!((a.point_at(h.t1) - b.point_at(h.t2.unwrap())).length() <= 2e-5);
    }
    let parallel = bezier([-1., 1., 0.], [1., 3., 0.]);
    assert!(
        first
            .intersections_with(&parallel, 1e-5)
            .unwrap()
            .intersections
            .is_empty()
    );
}
#[test]
fn sampled_self_intersection_uses_same_metric_adapter_and_keeps_real_parameter_separation() {
    // 一阶B样条为三条原线段；非邻对唯一交点(0,0)，原参数分别1/8与7/8。
    let curve = ParametricCurve::BSpline {
        degree: 1,
        control_points: vec![
            point(-1., -1., 0.),
            point(1., 1., 0.),
            point(-1., 1., 0.),
            point(1., -1., 0.),
        ],
        knots: vec![0., 0., 0.25, 0.75, 1., 1.],
        weights: vec![1.; 4],
        closed: false,
    };
    let hits = curve.self_intersections(1e-5).unwrap().intersections;
    assert_eq!(hits.len(), 1, "{hits:?}");
    let h = hits[0];
    near(h.t1, 1. / 8.);
    near(h.t2.unwrap(), 7. / 8.);
    near(h.point.x, 0.);
    near(h.point.y, 0.);
    near(h.point.z, 0.);
    assert!(h.t2.unwrap() - h.t1 > 0.5);
    assert!((curve.point_at(h.t1) - curve.point_at(h.t2.unwrap())).length() <= 2e-5);
    // 单调折线没有非邻自交；原分支不得把近点seed当最终交点。
    let simple = ParametricCurve::BSpline {
        degree: 1,
        control_points: vec![
            point(-1., -1., 0.),
            point(0., 0., 0.),
            point(1., 0., 0.),
            point(2., 1., 0.),
        ],
        knots: vec![0., 0., 0.25, 0.75, 1., 1.],
        weights: vec![1.; 4],
        closed: false,
    };
    assert!(
        simple
            .self_intersections(1e-5)
            .unwrap()
            .intersections
            .is_empty()
    );
}
