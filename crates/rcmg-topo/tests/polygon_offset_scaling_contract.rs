//! 规模/默认容量回归；约束实际工作增长，不用不稳定的墙钟阈值模拟测试。
use rcmg_core::XY;
use rcmg_curve::offset::stroke::StrokeOptions;
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::{PolygonOptions, offset_polygons};
#[test]
fn dense_convex_contours_expand_and_erode_with_default_budgets_and_linear_outline_storage() {
    for distance in [0.5, -0.5] {
        let mut previous = 0;
        for n in [256, 1024, 4096] {
            let input = [Polygon2::new(
                (0..n)
                    .map(|i| {
                        let t = i as f64 / n as f64 * core::f64::consts::TAU;
                        XY::new(10. * t.cos(), 10. * t.sin())
                    })
                    .collect(),
            )];
            let result = offset_polygons(
                &input,
                distance,
                StrokeOptions::default(),
                PolygonOptions::default(),
            )
            .unwrap();
            assert_eq!(result.generated.len(), 1);
            assert_eq!(result.generated[0].piece.polygon.vertices.len(), n);
            assert_eq!(result.generated[0].piece.sources.len(), n);
            assert_eq!(result.polygons.regions.len(), 1);
            let angle = core::f64::consts::PI / n as f64;
            let radius = 10. + distance / angle.cos();
            let expected = n as f64 * 0.5 * radius * radius * (2. * angle).sin();
            assert!((result.polygons.area_m2().unwrap() - expected).abs() < 1e-8);
            if previous > 0 {
                assert!(result.polygons.work_units < previous * 6);
            }
            previous = result.polygons.work_units;
        }
    }
}
