//! 原Triangle::plane公开合同：尺度不改变绕序，非法或共线输入不能发布NaN平面。
use rcmg_core::XYZ;
use rcmg_spatial::{BspPlane, Triangle};

const ORDERS: [([usize; 3], f64); 6] = [
    ([0, 1, 2], 1.),
    ([0, 2, 1], -1.),
    ([1, 0, 2], -1.),
    ([1, 2, 0], 1.),
    ([2, 0, 1], 1.),
    ([2, 1, 0], -1.),
];

fn finite_unit(plane: BspPlane, expected_z: f64) {
    assert!(
        [
            plane.normal().x,
            plane.normal().y,
            plane.normal().z,
            plane.distance()
        ]
        .into_iter()
        .all(f64::is_finite),
        "不得发布非有限平面：{plane:?}"
    );
    assert!((plane.normal().length_squared() - 1.).abs() < 1e-6);
    assert!(plane.normal().x.abs() < 1e-6 && plane.normal().y.abs() < 1e-6);
    assert!(
        (plane.normal().z - expected_z).abs() < 1e-6,
        "法向必须遵守原顶点绕序"
    );
}

fn verify_orders(scale: f32, translation: XYZ<f32>) {
    let points = [
        translation,
        translation + XYZ::new(2. * scale, 0., 0.),
        translation + XYZ::new(0., 3. * scale, 0.),
    ];
    for (order, sign) in ORDERS {
        let triangle = Triangle::new(points[order[0]], points[order[1]], points[order[2]]);
        let plane = triangle.plane().unwrap().unwrap_or_else(|| {
            panic!(
                "非退化三角必须有平面：scale={scale}, translation={translation:?}, order={order:?}"
            )
        });
        finite_unit(plane, sign);
        // 单独使用原存储顶点与返回系数复核残差，不使用被测distance_to_point。
        for point in points {
            let distance = plane.normal().x * f64::from(point.x)
                + plane.normal().y * f64::from(point.y)
                + plane.normal().z * f64::from(point.z)
                - plane.distance();
            assert!(distance.abs() <= f64::from(scale) * 1e-6);
        }
    }
}

#[test]
fn all_six_vertex_orders_are_an_oriented_plane_positive_control() {
    verify_orders(1., XYZ::ZERO);
    verify_orders(1., XYZ::new(8., -4., 2.));
}

#[test]
fn scaled_and_translated_nonzero_triangles_keep_the_same_plane() {
    for exponent in [-80, -24, 0, 24, 80] {
        let scale = 2_f32.powi(exponent);
        verify_orders(scale, XYZ::ZERO);
        verify_orders(scale, XYZ::new(8., -4., 2.) * scale);
    }
}

#[test]
fn nonfinite_coordinates_never_produce_a_plane() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for vertex in 0..3 {
            for coordinate in 0..3 {
                let mut points = [XYZ::ZERO, XYZ::new(1., 0., 0.), XYZ::new(0., 1., 0.)];
                points[vertex][coordinate] = value;
                assert!(
                    Triangle::new(points[0], points[1], points[2])
                        .plane()
                        .is_err(),
                    "非法输入必须显式失败而不是被当成共线：{points:?}"
                );
            }
        }
    }
}

#[test]
fn exactly_collinear_or_repeated_points_have_no_plane_at_any_scale() {
    for exponent in [-80, 0, 80] {
        let scale = 2_f32.powi(exponent);
        let p = XYZ::new(scale, scale, scale);
        for points in [[XYZ::ZERO, p, p * 2.], [XYZ::ZERO, p, p], [p, p, p]] {
            assert!(
                Triangle::new(points[0], points[1], points[2])
                    .plane()
                    .unwrap()
                    .is_none()
            );
        }
    }
}

#[test]
fn extreme_f32_cancellation_does_not_erase_a_noncollinear_plane() {
    let smallest = f32::from_bits(1);
    let points = [
        XYZ::new(f32::MAX, f32::MAX, 0.),
        XYZ::ZERO,
        XYZ::new(smallest, smallest * 2., 0.),
    ];
    // 精确二维行列式是-MAX*minsub<0；原f32/f64差后叉积会消去成零。
    // 所在平面仍是可精确表示的z=0，不能因中间数值步骤擦掉合法几何。
    for (order, sign) in ORDERS {
        let plane = Triangle::new(points[order[0]], points[order[1]], points[order[2]])
            .plane()
            .unwrap()
            .expect("精确非共线且输出可表示");
        finite_unit(plane, -sign);
        assert_eq!(plane.distance(), 0.);
    }
}
