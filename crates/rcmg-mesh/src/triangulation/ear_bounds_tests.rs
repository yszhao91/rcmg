//! 广相只能裁掉不可能的点，认证包含、边界和错误仍由原谓词决定。
use super::*;
#[test]
fn candidate_filter_matches_original_predicate_without_dropping_boundary_or_invalid_points() {
    for corners in [
        [[0., 0.], [1., 0.], [0., 1.]],
        [[-3., 2.], [6., -2.], [1., 4.]],
        [[0., 0.], [1., 1.], [2., 2.]],
    ] {
        let bounds = candidate_bounds(corners);
        // 生产find_ear先认证CCW>0；退化角点的闭半平面不代表有界三角形。
        let eligible = orientation(corners[0], corners[1], corners[2]).unwrap() > 0;
        for x in -40..40 {
            for y in -40..40 {
                let p = [x as f64 / 4., y as f64 / 4.];
                let expected = eligible && inside_triangle(p, corners).unwrap();
                let actual = eligible
                    && possibly_inside_bounds(p, bounds)
                    && inside_triangle(p, corners).unwrap();
                assert_eq!(actual, expected, "{p:?} {corners:?}");
            }
        }
        for point in corners {
            assert!(possibly_inside_bounds(point, bounds));
        }
        assert!(possibly_inside_bounds([f64::NAN, 0.], bounds));
        assert!(possibly_inside_bounds([0., f64::INFINITY], bounds));
    }
}
#[test]
fn distant_grid_candidates_do_not_enter_expensive_certified_predicates() {
    let bounds = candidate_bounds([[0., 0.], [1., 0.], [0., 1.]]);
    let mut admitted = 0;
    for x in -100..100 {
        for y in -100..100 {
            admitted += usize::from(possibly_inside_bounds([x as f64, y as f64], bounds));
        }
    }
    assert_eq!(admitted, 4);
}

#[test]
fn collinear_public_outer_loop_keeps_typed_degenerate_error() {
    let outer = [[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]
        .map(|point| PlanarPolygonVertex { point, payload: () });
    assert_eq!(
        super::super::triangulate_planar_polygon(
            &outer,
            &[],
            super::super::PolygonTriangulationOptions {
                distance_tolerance: 1.0e-8,
            },
        ),
        Err(PolygonTriangulationError::DegenerateLoop)
    );
}
