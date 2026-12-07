//! 测试专用距离/射线oracle，不调用被测分割、定位或布尔实现。
use rcmg_core::XY;
use rcmg_curve::offset::stroke::{OffsetCap, OffsetJoin, StrokeOptions};
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::*;

fn ring(points: &[[f64; 2]]) -> Polygon2<f64> {
    Polygon2::new(points.iter().map(|p| XY::new(p[0], p[1])).collect())
}
fn contains(point: [f64; 2], rings: &[Polygon2<f64>]) -> bool {
    let [x, y] = point;
    let mut inside = false;
    for r in rings {
        for (a, b) in r.vertices.iter().zip(r.vertices.iter().cycle().skip(1)) {
            if (a.y > y) != (b.y > y) && x < (b.x - a.x) * (y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
    }
    inside
}
fn distance(point: [f64; 2], paths: &[Polygon2<f64>], closed: bool) -> f64 {
    let [x, y] = point;
    let mut nearest = f64::INFINITY;
    for path in paths {
        let n = path.vertices.len();
        for i in 0..if closed { n } else { n.saturating_sub(1) } {
            let (a, b) = (path.vertices[i], path.vertices[(i + 1) % n]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let t = (((x - a.x) * dx + (y - a.y) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            nearest = nearest.min((x - a.x - t * dx).hypot(y - a.y - t * dy));
        }
    }
    nearest
}
fn styles() -> StrokeOptions {
    StrokeOptions {
        join: OffsetJoin::Round,
        cap: OffsetCap::Round,
        arc_tolerance_m: 1e-4,
        ..Default::default()
    }
}
#[test]
fn round_material_offsets_match_independent_signed_distance_on_concavities_and_holes() {
    let rect = ring(&[[0., 0.], [10., 0.], [10., 6.], [0., 6.]]);
    let cases = [
        vec![rect.clone()],
        vec![rect, ring(&[[3., 2.], [7., 2.], [7., 4.], [3., 4.]])],
        vec![ring(&[
            [0., 0.],
            [6., 0.],
            [6., 1.],
            [1., 1.],
            [1., 5.],
            [0., 5.],
        ])],
        vec![ring(&[[0., 0.], [4., 4.], [0., 4.], [4., 0.]])],
    ];
    let mut checked = 0;
    for (case, paths) in cases.iter().enumerate() {
        for amount in [0.35, -0.6] {
            let result =
                offset_polygons(paths, amount, styles(), PolygonOptions::default()).unwrap();
            let net = result.polygons.contours();
            for j in 0..71 {
                for i in 0..103 {
                    let point = [-2. + i as f64 * 0.1371, -2. + j as f64 * 0.1409];
                    let d = distance(point, paths, true);
                    if (d - amount.abs()).abs() < 0.0003 {
                        continue;
                    }
                    let expected = if amount > 0. {
                        contains(point, paths) || d < amount
                    } else {
                        contains(point, paths) && d > -amount
                    };
                    assert_eq!(
                        contains(point, &net),
                        expected,
                        "case={case}, d={amount}, point={point:?}, nearest={d}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 58_000);
}
#[test]
fn crossed_and_reversed_round_strokes_match_segment_distance_union() {
    let cases = [
        vec![ring(&[[0., 0.], [4., 4.], [0., 4.], [4., 0.]])],
        vec![ring(&[[0., 0.], [5., 0.], [0., 0.]])],
        vec![ring(&[[0., 0.], [4., 3.]]), ring(&[[4., 0.], [0., 3.]])],
    ];
    let mut checked = 0;
    for paths in &cases {
        for closed in [false, true] {
            let slices: Vec<_> = paths.iter().map(|p| p.vertices.as_slice()).collect();
            let result =
                stroke_polylines(&slices, closed, 0.3, styles(), PolygonOptions::default())
                    .unwrap();
            let net = result.polygons.contours();
            for j in 0..53 {
                for i in 0..73 {
                    let point = [-1. + i as f64 * 0.1001, -1. + j as f64 * 0.1109];
                    let d = distance(point, paths, closed);
                    if (d - 0.3).abs() < 0.0003 {
                        continue;
                    }
                    assert_eq!(
                        contains(point, &net),
                        d < 0.3,
                        "closed={closed} point={point:?} nearest={d}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 23_000);
}
