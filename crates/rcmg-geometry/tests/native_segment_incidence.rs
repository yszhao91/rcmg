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
