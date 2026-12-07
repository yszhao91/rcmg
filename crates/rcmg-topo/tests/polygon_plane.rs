//! 同一原f64 PlaneSurface框的投影/恢复，不重建另一份平面数学。
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::polygon::*;
#[test]
fn arbitrary_plane_round_trip_and_non_planar_rejection() {
    let plane = PlaneSurface::from_point_normal(XYZ::new(100., -40., 12.), XYZ::new(1., 2., 3.));
    let points = vec![
        plane.evaluate(0., 0.),
        plane.evaluate(3., 0.),
        plane.evaluate(3., 2.),
        plane.evaluate(0., 2.),
    ];
    let contours = project_polygon_contours(&plane, &[points], 1e-10).unwrap();
    let set = normalize_polygons(&contours, Default::default()).unwrap();
    assert!((set.area_m2().unwrap() - 6.).abs() < 1e-10);
    let restored = restore_polygon_boundaries(&plane, &set).unwrap();
    for (p, uv) in restored[0]
        .iter()
        .zip(&set.regions[0].outer.polygon.vertices)
    {
        assert!((*p - plane.evaluate(uv.x, uv.y)).length() < 1e-10);
    }
    let outside = plane.evaluate(0., 0.) + plane.u_axis.cross(plane.v_axis) * 0.01;
    assert_eq!(
        project_polygon_contours(&plane, &[vec![outside]], 1e-6),
        Err(PolygonError::NonPlanar)
    );
    let mut invalid = plane;
    invalid.v_axis = invalid.u_axis;
    assert_eq!(
        project_polygon_contours(&invalid, &[], 1e-6),
        Err(PolygonError::InvalidInput)
    );
    assert_eq!(
        restore_polygon_boundaries(&invalid, &set),
        Err(PolygonError::InvalidInput)
    );
}
