use rcmg_core::XY;
use rcmg_curve::offset::stroke::{OffsetCap, OffsetJoin, StrokeOptions};
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::*;

fn ring(points: &[[f64; 2]]) -> Polygon2<f64> {
    Polygon2::new(points.iter().map(|p| XY::new(p[0], p[1])).collect())
}
fn rectangle(x: f64, y: f64, w: f64, h: f64) -> Polygon2<f64> {
    ring(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]])
}
#[test]
fn global_work_and_generation_budgets_cancel_atomically() {
    let input = [rectangle(0., 0., 10., 6.)];
    let full = offset_polygons(
        &input,
        1.,
        StrokeOptions::default(),
        PolygonOptions::default(),
    )
    .unwrap();
    let needed = full.polygons.work_units;
    let r = offset_polygons(
        &input,
        1.,
        StrokeOptions::default(),
        PolygonOptions {
            max_work: needed - 1,
            ..Default::default()
        },
    );
    assert_eq!(r.unwrap_err(), PolygonError::BudgetExceeded);
    let mut previous = 0;
    let r = offset_polygons_with(
        &input,
        1.,
        StrokeOptions::default(),
        PolygonOptions::default(),
        |n| {
            assert!(n >= previous);
            previous = n;
            n < needed
        },
    );
    assert_eq!(r.unwrap_err(), PolygonError::Cancelled);
    assert_eq!(
        offset_polygons(
            &input,
            1.,
            StrokeOptions {
                max_generated_vertices: 3,
                ..Default::default()
            },
            PolygonOptions::default()
        )
        .unwrap_err(),
        PolygonError::BudgetExceeded
    );
}
#[test]
fn invalid_inputs_and_empty_sets_are_not_fake_successes() {
    for w in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(
            stroke_polylines(
                &[],
                false,
                w,
                StrokeOptions::default(),
                PolygonOptions::default()
            )
            .unwrap_err(),
            PolygonError::InvalidInput
        );
    }
    assert_eq!(
        offset_polygons(
            &[],
            f64::NAN,
            StrokeOptions::default(),
            PolygonOptions::default()
        )
        .unwrap_err(),
        PolygonError::InvalidInput
    );
    let r = offset_polygons(&[], 1., StrokeOptions::default(), PolygonOptions::default()).unwrap();
    assert!(r.polygons.regions.is_empty());
}

#[test]
fn crossed_open_round_stroke_is_legal_material() {
    let path = [
        XY::new(0., 0.),
        XY::new(4., 4.),
        XY::new(0., 4.),
        XY::new(4., 0.),
    ];
    let raw = rcmg_curve::offset::stroke::stroke_pieces(
        &path,
        false,
        0.3,
        StrokeOptions {
            join: OffsetJoin::Round,
            cap: OffsetCap::Round,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!raw.pieces.is_empty());
    let result = stroke_polylines(
        &[&path],
        false,
        0.3,
        StrokeOptions {
            join: OffsetJoin::Round,
            cap: OffsetCap::Round,
            ..Default::default()
        },
        PolygonOptions::default(),
    )
    .unwrap();
    assert!(!result.polygons.regions.is_empty());
}
