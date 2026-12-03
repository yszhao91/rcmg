//! 原API可以表达的正常输出Before；不伪造取消API编译红。
#[path = "support/polygon_work.rs"]
mod support;

use rcmg_mesh::triangulate_planar_polygon;
use support::{area, cases, options};

#[test]
fn polygon_work_before_original_triangle_and_square_payload_goldens() {
    for (index, (outer, holes, points, expected)) in cases().into_iter().take(2).enumerate() {
        let triangles = triangulate_planar_polygon(&outer, &holes, options()).unwrap();
        let golden = if index == 0 {
            vec![[0, 1, 2]]
        } else {
            vec![[3, 0, 1], [1, 2, 3]]
        };
        assert_eq!(triangles, golden);
        assert!((area(&triangles, &points) - expected).abs() < 1.0e-12);
    }
}

#[test]
fn polygon_work_before_equal_rightmost_signed_zero_holes_keep_area_and_payloads() {
    let (outer, holes, points, expected) = cases().pop().unwrap();
    let triangles = triangulate_planar_polygon(&outer, &holes, options()).unwrap();
    assert_eq!(triangles.len(), 14);
    assert!((area(&triangles, &points) - expected).abs() < 1.0e-12);
    assert!(
        triangles
            .iter()
            .flatten()
            .all(|index| *index < points.len())
    );
}
