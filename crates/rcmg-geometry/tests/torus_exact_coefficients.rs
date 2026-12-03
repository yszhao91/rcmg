//! 非单位斜轴与非整数参数的解析切触，不能靠系数容差补造根。
use rcmg_core::XYZ;
use rcmg_geometry::{
    Ray,
    ray_torus::{TorusIntersectionOptions, torus_line_intersections},
};

#[test]
fn oblique_nonunit_axis_keeps_exact_double_roots() {
    // 轴(0,3,4)的长度为5，y/z偏移正好位于管半径5的最高截面。
    for direction_scale in [1.0_f32, 3.0] {
        let roots = torus_line_intersections(
            &Ray {
                origin: XYZ::new(10.0, 3.0, 4.0),
                direction: -XYZ::X * direction_scale,
            },
            XYZ::ZERO,
            XYZ::new(0.0, 3.0, 4.0),
            8.0,
            5.0,
            TorusIntersectionOptions::default(),
        )
        .unwrap();
        assert_eq!(roots.len(), 2, "{roots:?}");
        for (actual, expected) in roots
            .iter()
            .zip([2.0 / direction_scale, 18.0 / direction_scale])
        {
            assert!((actual - expected).abs() <= 1e-6, "{actual} != {expected}");
        }
    }
}

#[test]
fn adjacent_float_planes_separate_miss_tangent_and_four_hits() {
    for (height, count) in [(0.5_f32.next_up(), 0), (0.5, 2), (0.5_f32.next_down(), 4)] {
        let roots = torus_line_intersections(
            &Ray {
                origin: XYZ::new(3.0, height, 0.0),
                direction: -XYZ::X,
            },
            XYZ::ZERO,
            XYZ::Y,
            2.0,
            0.5,
            TorusIntersectionOptions::default(),
        )
        .unwrap();
        assert_eq!(roots.len(), count, "height={height}, roots={roots:?}");
    }
}
