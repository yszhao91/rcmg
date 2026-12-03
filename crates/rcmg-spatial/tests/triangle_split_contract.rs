//! 公共三角半空间裁剪合同：解析面积、原有向边界及独立半空间检查。

use rcmg_core::XYZ;
use rcmg_spatial::{BspPlane, SplitResult, Triangle, split_triangle};

const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn wide(point: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(point.x), f64::from(point.y), f64::from(point.z))
}

fn area_vector(triangle: &Triangle) -> XYZ<f64> {
    let [a, b, c] = triangle.vertices.map(wide);
    (b - a).cross(c - a) * 0.5
}

fn area(triangles: &[Triangle]) -> f64 {
    triangles
        .iter()
        .map(|triangle| area_vector(triangle).length())
        .sum()
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= expected.abs() * 2e-6,
        "actual={actual}, expected={expected}"
    );
}

fn verify(source: &Triangle, plane: &BspPlane, tolerance: f32, split: &SplitResult) {
    let normal = area_vector(source);
    let total = normal.length();
    close(area(&split.front) + area(&split.back), total);
    for (triangles, sign) in [(&split.front, 1.0_f64), (&split.back, -1.0)] {
        for triangle in triangles {
            let child = area_vector(triangle);
            assert!(child.length() > 0.0, "不得输出零面积片：{triangle:?}");
            assert!(
                child.dot(normal) > 0.0,
                "子片反向：{source:?} -> {triangle:?}"
            );
            for point in triangle.vertices.map(wide) {
                let distance = plane.normal().dot(point) - plane.distance();
                assert!(sign * distance >= -f64::from(tolerance) * 2.0);
                // 每个输出点必须仍在原三角材料域内，不以面积相等掩盖越界交错片。
                for edge in 0..3 {
                    let a = wide(source.vertices[edge]);
                    let b = wide(source.vertices[(edge + 1) % 3]);
                    assert!((b - a).cross(point - a).dot(normal) >= -total * total * 2e-6);
                }
            }
        }
    }
}

fn permuted(points: [XYZ<f32>; 3], order: [usize; 3]) -> Triangle {
    Triangle::new(points[order[0]], points[order[1]], points[order[2]])
}

#[test]
fn all_six_vertex_orders_preserve_material_area_and_winding() {
    for scale in [1e-12_f32, 1.0, 1e12] {
        let points = [
            XYZ::new(-2.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
            XYZ::new(2.0, 3.0, 0.0),
        ]
        .map(|point| point * scale);
        let plane = BspPlane::new(XYZ::new(1.0, 0.0, 0.0), 0.0).unwrap();
        for order in ORDERS {
            let source = permuted(points, order);
            let split = split_triangle(&source, &plane, f64::from(scale) * 1e-6).unwrap();
            assert_eq!((split.front.len(), split.back.len()), (2, 1));
            verify(&source, &plane, scale * 1e-6, &split);
            close(area(&split.front), 4.5 * f64::from(scale).powi(2));
            close(area(&split.back), 1.5 * f64::from(scale).powi(2));
        }
    }
}

#[test]
fn one_boundary_vertex_and_two_opposite_vertices_produce_two_faces() {
    let points = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(-2.0, 2.0, 0.0),
    ];
    let plane = BspPlane::new(XYZ::new(1.0, 0.0, 0.0), 0.0).unwrap();
    for order in ORDERS {
        let source = permuted(points, order);
        let split = split_triangle(&source, &plane, 1e-6).unwrap();
        assert_eq!((split.front.len(), split.back.len()), (1, 1));
        verify(&source, &plane, 1e-6, &split);
        close(area(&split.front), 1.0);
        close(area(&split.back), 1.0);
        for piece in split.front.iter().chain(&split.back) {
            assert!(piece.vertices.contains(&points[0]));
            assert!(piece.vertices.contains(&XYZ::new(0.0, 1.0, 0.0)));
        }
    }
}

#[test]
fn touching_one_or_two_boundary_vertices_keeps_exact_source_on_its_side() {
    let plane = BspPlane::new(XYZ::new(1.0, 0.0, 0.0), 0.0).unwrap();
    for side in [-1.0, 1.0] {
        for points in [
            [
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(side, 0.0, 0.0),
                XYZ::new(side, 1.0, 0.0),
            ],
            [
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
                XYZ::new(side, 0.0, 0.0),
            ],
        ] {
            for order in ORDERS {
                let source = permuted(points, order);
                let split = split_triangle(&source, &plane, 1e-6).unwrap();
                verify(&source, &plane, 1e-6, &split);
                let (kept, empty) = if side > 0.0 {
                    (&split.front, &split.back)
                } else {
                    (&split.back, &split.front)
                };
                assert_eq!(kept.len(), 1);
                assert!(empty.is_empty());
                assert_eq!(kept[0].vertices, source.vertices);
            }
        }
    }
}

#[test]
fn fully_coplanar_source_has_single_front_owner_for_every_order() {
    let points = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 2.0, 0.0),
        XYZ::new(0.0, 0.0, 3.0),
    ];
    for side in [-1.0, 1.0] {
        let plane = BspPlane::new(XYZ::new(side, 0.0, 0.0), 0.0).unwrap();
        for order in ORDERS {
            let source = permuted(points, order);
            let split = split_triangle(&source, &plane, 1e-6).unwrap();
            assert!(split.back.is_empty());
            assert_eq!(split.front.len(), 1);
            assert_eq!(split.front[0].vertices, source.vertices);
        }
    }
}

#[test]
fn reversing_or_rescaling_plane_swaps_sides_without_flipping_faces() {
    let points = [
        XYZ::new(3.0, -2.0, 1.25),
        XYZ::new(3.0, 2.0, 1.25),
        XYZ::new(3.0, 2.0, 4.25),
    ];
    for order in ORDERS {
        let source = permuted(points, order);
        for factor in [1e-4_f64, 1.0, 1e4] {
            for sign in [-1.0, 1.0] {
                let plane = BspPlane::new(XYZ::new(0.0, sign * factor, 0.0), 0.0).unwrap();
                let split = split_triangle(&source, &plane, 1e-6).unwrap();
                verify(&source, &plane, 1e-6, &split);
                let expected_front = if sign > 0.0 { 4.5 } else { 1.5 };
                close(area(&split.front), expected_front);
                close(area(&split.back), 6.0 - expected_front);
            }
        }
    }
}

#[test]
fn translated_plane_and_tolerance_band_preserve_original_material() {
    for offset in [0.0, 3.0] {
        let points = [
            XYZ::new(offset + 5e-5, 0.0, 2.0),
            XYZ::new(offset + 2.0, 0.0, 2.0),
            XYZ::new(offset - 2.0, 2.0, 2.0),
        ];
        let plane = BspPlane::new(XYZ::new(1.0, 0.0, 0.0), f64::from(offset)).unwrap();
        for order in ORDERS {
            let source = permuted(points, order);
            let split = split_triangle(&source, &plane, 1e-4).unwrap();
            assert_eq!((split.front.len(), split.back.len()), (1, 1));
            verify(&source, &plane, 1e-4, &split);
            assert!(split.front[0].vertices.contains(&points[0]));
            assert!(split.back[0].vertices.contains(&points[0]));
        }
    }
}
