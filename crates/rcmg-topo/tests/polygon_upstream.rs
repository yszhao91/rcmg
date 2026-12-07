//! iOverlay 9.2.1 hierarchy_touch_tests的材料域回归；上游MIT许可同Geometry NOTICE。
//! 仅复用输入几何与独立面积，不用上游运行时给RCMG实现提供答案。
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::{PolygonFillRule, PolygonOptions, normalize_polygons};
fn ring(points: &[[f64; 2]]) -> Polygon2<f64> {
    Polygon2::new(points.iter().map(|p| XY::new(p[0], p[1])).collect())
}
#[test]
fn island_touching_hole_boundary_does_not_steal_its_parent() {
    for island in [
        [[2., 10.], [6., 8.], [8., 10.], [6., 12.]],
        [[10., 2.], [12., 6.], [10., 8.], [8., 6.]],
        [[18., 10.], [14., 12.], [12., 10.], [14., 8.]],
        [[10., 18.], [8., 14.], [10., 12.], [12., 14.]],
    ] {
        let input = [
            ring(&[[0., 0.], [20., 0.], [20., 20.], [0., 20.]]),
            ring(&[[2., 2.], [2., 18.], [18., 18.], [18., 2.]]),
            ring(&island),
        ];
        let result = normalize_polygons(
            &input,
            PolygonOptions {
                subject_fill: PolygonFillRule::NonZero,
                ..Default::default()
            },
        )
        .unwrap();
        assert!((result.area_m2().unwrap() - 156.).abs() < 1e-10);
        assert_eq!(result.regions.len(), 2);
        assert_eq!(
            result.regions.iter().map(|r| r.holes.len()).sum::<usize>(),
            1
        );
    }
}
#[test]
fn four_point_touching_holes_retain_four_islands() {
    let mut input = vec![ring(&[[0., 0.], [40., 0.], [40., 40.], [0., 40.]])];
    for rotation in 0..4 {
        let rotate = |mut p: [f64; 2]| {
            for _ in 0..rotation {
                p = [40. - p[1], p[0]];
            }
            p
        };
        input.push(ring(
            &[[20., 20.], [14., 28.], [20., 36.], [26., 28.]].map(rotate),
        ));
        input.push(ring(
            &[[19., 27.], [21., 27.], [21., 29.], [19., 29.]].map(rotate),
        ));
    }
    for reverse in [false, true] {
        if reverse {
            input.reverse();
        }
        let result = normalize_polygons(
            &input,
            PolygonOptions {
                subject_fill: PolygonFillRule::NonZero,
                ..Default::default()
            },
        )
        .unwrap();
        assert!((result.area_m2().unwrap() - 1232.).abs() < 1e-10);
        assert_eq!(result.regions.len(), 5);
        assert_eq!(
            result.regions.iter().map(|r| r.holes.len()).sum::<usize>(),
            4
        );
    }
}
