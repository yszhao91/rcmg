//! 原Algo平面偏移迁到唯一材料Owner；保原两测试身份并核真实几何。
use rcmg_core::{XY, XYZ};
use rcmg_curve::offset::stroke::StrokeOptions;
use rcmg_geometry::Polygon2;
use rcmg_surface::PlaneSurface;
use rcmg_topo::polygon::*;

#[test]
fn test_offset_planar_curve() {
    // 原有效方形，旧平均切线使0.1m变成0.0707106781m。
    let input = [Polygon2::new(vec![
        XY::new(0., 0.),
        XY::new(1., 0.),
        XY::new(1., 1.),
        XY::new(0., 1.),
    ])];
    let before = input.clone();
    let r = offset_polygons(
        &input,
        -0.1,
        StrokeOptions::default(),
        PolygonOptions::default(),
    )
    .unwrap();
    assert_eq!(r.polygons.regions.len(), 1);
    assert!(r.polygons.regions[0].holes.is_empty());
    let ring = &r.polygons.regions[0].outer;
    assert_eq!(ring.polygon.vertices.len(), 4);
    assert_eq!(ring.sources.len(), 4);
    for point in &ring.polygon.vertices {
        for value in [point.x, point.y] {
            assert!(
                (value - 0.1).abs() < 1e-8 || (value - 0.9).abs() < 1e-8,
                "wrong offset support line: {value}"
            );
        }
    }
    assert!((r.polygons.area_m2().unwrap() - 0.64).abs() < 1e-8);
    assert_eq!(input, before);
}

#[test]
fn test_offset_planar_curve_single_point() {
    // 点没有二维材料；空集是该集合合同的真实结果，不能生成NaN伪边界。
    let input = [Polygon2::new(vec![XY::new(0., 0.)])];
    let r = offset_polygons(
        &input,
        -0.1,
        StrokeOptions::default(),
        PolygonOptions::default(),
    )
    .unwrap();
    assert!(r.polygons.regions.is_empty());
    assert_eq!(r.polygons.area_m2().unwrap(), 0.);
    assert!(r.generated.is_empty());
}

#[test]
fn planar_migration_rejects_nonfinite_input_instead_of_publishing_nan() {
    let input = [Polygon2::new(vec![
        XY::new(f64::NAN, 0.),
        XY::new(1., 0.),
        XY::new(0., 1.),
    ])];
    assert_eq!(
        offset_polygons(
            &input,
            -0.1,
            StrokeOptions::default(),
            PolygonOptions::default()
        )
        .unwrap_err(),
        PolygonError::InvalidInput
    );
}

#[test]
fn planar_migration_does_not_silently_drop_the_third_coordinate() {
    let plane = PlaneSurface::from_point_normal(XYZ::new(0., 0., 0.), XYZ::new(0., 0., 1.));
    let ring = vec![
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(1., 1., 0.1),
        XYZ::new(0., 1., 0.),
    ];
    assert_eq!(
        project_polygon_contours(&plane, &[ring], 1e-9).unwrap_err(),
        PolygonError::NonPlanar
    );
}
