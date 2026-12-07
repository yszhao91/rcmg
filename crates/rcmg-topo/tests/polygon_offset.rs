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
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected} (±{tolerance})"
    );
}
#[test]
fn rectangle_signed_offsets_and_disappearance_are_material_operations() {
    let input = [rectangle(0., 0., 10., 6.)];
    for (d, expected) in [(1., 96.), (-1., 32.), (-3., 0.), (-4., 0.), (0., 60.)] {
        let result = offset_polygons(
            &input,
            d,
            StrokeOptions::default(),
            PolygonOptions::default(),
        )
        .unwrap();
        close(result.polygons.area_m2().unwrap(), expected, 1e-8);
        assert_eq!(result.polygons.regions.len(), usize::from(expected > 0.));
        close(result.normalized_input.area_m2().unwrap(), 60., 1e-8);
    }
    assert_eq!(input[0], rectangle(0., 0., 10., 6.));
}
#[test]
fn holes_shrink_expand_and_vanish_without_winding_guessing() {
    let input = [rectangle(0., 0., 10., 10.), rectangle(3., 3., 4., 4.)];
    for (d, expected, holes) in [(1., 140., 1), (-1., 28., 1), (2., 196., 0)] {
        let r = offset_polygons(
            &input,
            d,
            StrokeOptions::default(),
            PolygonOptions::default(),
        )
        .unwrap();
        close(r.polygons.area_m2().unwrap(), expected, 1e-7);
        assert_eq!(
            r.polygons
                .regions
                .iter()
                .map(|r| r.holes.len())
                .sum::<usize>(),
            holes
        );
    }
}
#[test]
fn erosion_splits_a_neck_and_dilation_merges_islands() {
    let input = [ring(&[
        [0., 0.],
        [4., 0.],
        [4., 1.5],
        [6., 1.5],
        [6., 0.],
        [10., 0.],
        [10., 4.],
        [6., 4.],
        [6., 2.5],
        [4., 2.5],
        [4., 4.],
        [0., 4.],
    ])];
    let r = offset_polygons(
        &input,
        -0.6,
        StrokeOptions::default(),
        PolygonOptions::default(),
    )
    .unwrap();
    assert_eq!(r.polygons.regions.len(), 2);
    close(r.polygons.area_m2().unwrap(), 2. * 2.8 * 2.8, 1e-7);
    let islands = [rectangle(0., 0., 2., 2.), rectangle(2.5, 0., 2., 2.)];
    let r = offset_polygons(
        &islands,
        0.4,
        StrokeOptions::default(),
        PolygonOptions::default(),
    )
    .unwrap();
    assert_eq!(r.polygons.regions.len(), 1);
    close(r.polygons.area_m2().unwrap(), 5.3 * 2.8, 1e-7);
}
#[test]
fn joins_have_distinct_analytic_areas_and_bounded_round_error() {
    let input = [rectangle(0., 0., 10., 6.)];
    for (join, expected, tolerance) in [
        (OffsetJoin::Miter { limit: 2. }, 96., 1e-8),
        (OffsetJoin::Bevel, 94., 1e-8),
        (OffsetJoin::Round, 92. + core::f64::consts::PI, 0.001),
        (
            OffsetJoin::Square,
            96. - 2. * (2. - 2f64.sqrt()).powi(2),
            1e-8,
        ),
    ] {
        let r = offset_polygons(
            &input,
            1.,
            StrokeOptions {
                join,
                arc_tolerance_m: 1e-5,
                ..Default::default()
            },
            PolygonOptions::default(),
        )
        .unwrap();
        close(r.polygons.area_m2().unwrap(), expected, tolerance);
    }
}
#[test]
fn three_caps_match_line_rectangle_and_capsule_area() {
    let p = [XY::new(0., 0.), XY::new(10., 0.)];
    for (cap, expected, tolerance) in [
        (OffsetCap::Butt, 20., 1e-8),
        (OffsetCap::Square, 24., 1e-8),
        (OffsetCap::Round, 20. + core::f64::consts::PI, 0.001),
    ] {
        let r = stroke_polylines(
            &[&p],
            false,
            1.,
            StrokeOptions {
                cap,
                arc_tolerance_m: 1e-5,
                ..Default::default()
            },
            PolygonOptions::default(),
        )
        .unwrap();
        close(r.polygons.area_m2().unwrap(), expected, tolerance);
    }
}
#[test]
fn closed_stroke_is_a_ring_not_filled_dilation() {
    let p = rectangle(0., 0., 10., 6.);
    let r = stroke_polylines(
        &[&p.vertices],
        true,
        1.,
        StrokeOptions::default(),
        PolygonOptions::default(),
    )
    .unwrap();
    close(r.polygons.area_m2().unwrap(), 64., 1e-7);
    assert_eq!(r.polygons.regions[0].holes.len(), 1);
}
#[test]
fn scale_translation_and_reversed_path_preserve_geometry() {
    for scale in [1e-6, 1., 1e6] {
        for translation in [0., 1e6 * scale] {
            let input = [rectangle(translation, translation, 10. * scale, 6. * scale)];
            let options = PolygonOptions {
                tolerance_m: 1e-9 * scale,
                ..Default::default()
            };
            let r = offset_polygons(&input, scale, StrokeOptions::default(), options).unwrap();
            close(r.polygons.area_m2().unwrap() / scale.powi(2), 96., 1e-6);
            let mut reverse = input[0].vertices.clone();
            reverse.reverse();
            let rr = offset_polygons(
                &[Polygon2::new(reverse)],
                scale,
                StrokeOptions::default(),
                options,
            )
            .unwrap();
            close(rr.polygons.area_m2().unwrap() / scale.powi(2), 96., 1e-6);
        }
    }
}
#[test]
fn source_chain_has_no_out_of_range_operand_or_piece_identity() {
    let r = offset_polygons(
        &[rectangle(0., 0., 10., 6.)],
        1.,
        StrokeOptions::default(),
        PolygonOptions::default(),
    )
    .unwrap();
    for b in r.polygons.boundaries() {
        assert_eq!(b.polygon.vertices.len(), b.sources.len());
        for sources in &b.sources {
            assert!(!sources.is_empty());
            for s in sources {
                let vertices = if s.operand == 0 {
                    &r.normalized_input
                        .boundaries()
                        .nth(s.contour)
                        .unwrap()
                        .polygon
                        .vertices
                } else {
                    assert_eq!(s.operand, 1);
                    &r.generated[s.contour].piece.polygon.vertices
                };
                assert!(s.edge < vertices.len());
                assert!(s.parameters.iter().all(|t| (0.0..=1.0).contains(t)));
            }
        }
    }
}
