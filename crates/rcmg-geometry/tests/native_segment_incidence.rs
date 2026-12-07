//! f64线段关系与边绕数；原点/方向及来源参数分别验证。
use rcmg_core::XY;
use rcmg_geometry::line_incidence::{SegmentIntersection2 as Hit, intersect_segments_2d};
use rcmg_geometry::{winding_edges, winding_number};
fn segment(a: [f64; 2], b: [f64; 2]) -> [XY<f64>; 2] {
    [XY::new(a[0], a[1]), XY::new(b[0], b[1])]
}
#[test]
fn intersection_overlap_reversal_and_finite_domain() {
    let first = segment([0., 0.], [4., 4.]);
    let second = segment([0., 4.], [4., 0.]);
    assert_eq!(
        intersect_segments_2d(first, second).unwrap(),
        Hit::Point {
            point: XY::new(2., 2.),
            parameters: [0.5, 0.5]
        }
    );
    assert_eq!(
        intersect_segments_2d(segment([0., 0.], [4., 0.]), segment([3., 0.], [1., 0.])).unwrap(),
        Hit::Overlap {
            points: [XY::new(1., 0.), XY::new(3., 0.)],
            first: [0.25, 0.75],
            second: [1., 0.]
        }
    );
    assert_eq!(
        intersect_segments_2d(segment([0., 0.], [1., 0.]), segment([2., 0.], [3., 0.])).unwrap(),
        Hit::Disjoint
    );
    assert!(intersect_segments_2d(segment([0., 0.], [0., 0.]), second).is_err());
    assert!(intersect_segments_2d(segment([f64::NAN, 0.], [1., 0.]), second).is_err());
}
#[test]
fn indexed_edge_winding_has_same_boundary_and_half_open_contract() {
    let ring: [[f64; 2]; 4] = [[0., 0.], [3., 0.], [3., 3.], [0., 3.]];
    for p in [[1., 1.], [4., 1.], [0., 0.], [3., 1.], [1., 3.], [-0., 2.]] {
        let edges = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .filter(|(a, b)| p[1] >= a[1].min(b[1]) && p[1] <= a[1].max(b[1]))
            .map(|(&a, &b)| (a, b));
        assert_eq!(winding_edges(p, edges), winding_number(p, ring));
    }
}

#[test]
fn native_polygon_data_keeps_structural_operations_at_its_original_precision() {
    let points = vec![
        XY::new(1e12, 1e-12),
        XY::new(1e12 + 0.125, 2e-12),
        XY::new(1e12, 3e-12),
    ];
    let polygon = rcmg_geometry::Polygon2::<f64>::new(points.clone());
    assert_eq!(polygon.vertex_count(), 3);
    assert_eq!(
        polygon.reverse().vertices,
        points.into_iter().rev().collect::<Vec<_>>()
    );
}

#[test]
fn collinear_overlap_preserves_author_endpoints_instead_of_reevaluating_rounded_parameters() {
    let outer = segment([0., 0.], [1.2, 1.2]);
    let inner = segment([0.1, 0.1], [0.7, 0.7]);
    let Hit::Overlap { second, .. } = intersect_segments_2d(outer, inner).unwrap() else {
        panic!("正长度交叠不能丢成点")
    };
    assert_eq!(second, [0., 1.]);
}

#[test]
fn shared_endpoints_keep_parameter_direction_and_collinear_overlap() {
    for scale in [1e-30, 1., 1e30] {
        for reverse_a in [false, true] {
            for reverse_b in [false, true] {
                let mut a = segment([0., 0.], [4. * scale, 0.]);
                let mut b = segment([4. * scale, 0.], [4. * scale, 3. * scale]);
                if reverse_a {
                    a.reverse();
                }
                if reverse_b {
                    b.reverse();
                }
                assert_eq!(
                    intersect_segments_2d(a, b).unwrap(),
                    Hit::Point {
                        point: XY::new(4. * scale, 0.),
                        parameters: [
                            if reverse_a { 0. } else { 1. },
                            if reverse_b { 1. } else { 0. }
                        ],
                    }
                );
            }
        }
    }
    // 共享端点也可能同时有正长度交叠，不能被快速路径误缩成单点。
    assert!(matches!(
        intersect_segments_2d(segment([0., 0.], [4., 0.]), segment([4., 0.], [1., 0.])),
        Ok(Hit::Overlap {
            first: [0.25, 1.],
            second: [1., 0.],
            ..
        })
    ));
    assert_eq!(
        intersect_segments_2d(segment([0., 0.], [4., 0.]), segment([4., 0.], [8., 0.])).unwrap(),
        Hit::Point {
            point: XY::new(4., 0.),
            parameters: [1., 0.]
        }
    );
    // 两段包围盒重叠，但另一段始终位于同侧，过滤只能返回已认证无交。
    assert_eq!(
        intersect_segments_2d(segment([0., 0.], [4., 4.]), segment([1., 2.], [1.5, 3.])).unwrap(),
        Hit::Disjoint
    );
}
