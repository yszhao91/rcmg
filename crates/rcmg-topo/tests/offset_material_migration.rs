//! 原Curve自交检测/跳顶点裁剪迁往真实Geometry关系和Topo材料重构。
use rcmg_core::{XY, XYZ};
use rcmg_geometry::{Polygon2, segment_pair::closest_segment_pair};
use rcmg_surface::PlaneSurface;
use rcmg_topo::polygon::*;
#[test]
fn crossing_segments_use_real_three_dimensions() {
    let pair = closest_segment_pair(
        XYZ::new(0.0_f64, 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(0., 1., 0.),
        XYZ::new(1., 0., 0.),
    );
    assert!(pair.squared_distance < 1e-20);
    let separate = closest_segment_pair(
        XYZ::new(0.0_f64, 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(0., 1., 2.),
        XYZ::new(1., 0., 2.),
    );
    assert!((separate.squared_distance - 4.).abs() < 1e-12);
}
#[test]
fn original_trim_fixture_retains_actual_triangle_and_has_no_untrusted_flag() {
    let contour = Polygon2::new(vec![
        XY::new(0., 0.),
        XY::new(1., 1.),
        XY::new(1., -1.),
        XY::new(0., 0.),
    ]);
    let result = normalize_polygons(&[contour], PolygonOptions::default()).unwrap();
    assert_eq!(result.regions.len(), 1);
    assert!((result.area_m2().unwrap() - 1.).abs() < 1e-12);
    assert_eq!(result.regions[0].outer.polygon.vertices.len(), 3);
}
#[test]
fn bow_tie_in_arbitrary_plane_keeps_both_regions_and_true_intersection() {
    let plane = PlaneSurface::from_point_normal(XYZ::new(100., -40., 12.), XYZ::new(1., 2., 3.));
    let points = [(0., 0.), (1., 1.), (0., 1.), (1., 0.)]
        .into_iter()
        .map(|(u, v)| plane.evaluate(u, v))
        .collect();
    let projected = project_polygon_contours(&plane, &[points], 1e-10).unwrap();
    let result = normalize_polygons(&projected, PolygonOptions::default()).unwrap();
    assert_eq!(result.regions.len(), 2);
    assert!((result.area_m2().unwrap() - 0.5).abs() < 1e-10);
    let restored = restore_polygon_boundaries(&plane, &result).unwrap();
    let crossing = plane.evaluate(0.5, 0.5);
    for ring in restored {
        assert!(ring.iter().any(|p| (*p - crossing).length() < 1e-10));
    }
    assert!(
        result
            .boundaries()
            .all(|b| b.sources.len() == b.polygon.vertices.len())
    );
}
