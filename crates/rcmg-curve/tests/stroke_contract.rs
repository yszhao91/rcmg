use rcmg_core::XY;
use rcmg_curve::offset::stroke::*;

#[test]
fn repeated_points_preserve_real_source_indices_and_cap_ends() {
    let p = [
        XY::new(0., 0.),
        XY::new(0., 0.),
        XY::new(4., 0.),
        XY::new(4., 0.),
    ];
    let r = stroke_pieces(
        &p,
        false,
        1.,
        StrokeOptions {
            cap: OffsetCap::Square,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(r.pieces.len(), 1);
    let sources = &r.pieces[0].sources;
    for source in [
        StrokePieceSource::Edge(1),
        StrokePieceSource::Cap(0),
        StrokePieceSource::Cap(3),
    ] {
        assert!(sources.contains(&source));
    }
    for piece in &r.pieces {
        let v = &piece.polygon.vertices;
        let area: f64 = v
            .iter()
            .zip(v.iter().cycle().skip(1))
            .map(|(a, b)| a.x * b.y - a.y * b.x)
            .sum();
        assert!(area > 0.);
    }
}
#[test]
fn reversal_and_acute_miter_are_finite_and_bounded() {
    for join in [
        OffsetJoin::Bevel,
        OffsetJoin::Square,
        OffsetJoin::Miter { limit: 2. },
        OffsetJoin::Round,
    ] {
        for p in [
            vec![XY::new(0., 0.), XY::new(4., 0.), XY::new(0., 0.)],
            vec![XY::new(0., 0.), XY::new(4., 0.), XY::new(0., 0.0001)],
        ] {
            let r = stroke_pieces(
                &p,
                false,
                1.,
                StrokeOptions {
                    join,
                    ..Default::default()
                },
            )
            .unwrap();
            for point in r.pieces.iter().flat_map(|p| &p.polygon.vertices) {
                assert!(point.x.is_finite() && point.y.is_finite());
                assert!(point.x.abs() < 10. && point.y.abs() < 10.);
            }
        }
    }
}
#[test]
fn empty_paths_and_invalid_options_have_explicit_contracts() {
    for cap in [OffsetCap::Butt, OffsetCap::Square, OffsetCap::Round] {
        let r = stroke_pieces(
            &[XY::new(2., 3.)],
            false,
            1.,
            StrokeOptions {
                cap,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(r.pieces.is_empty());
    }
    for limit in [f64::NAN, f64::INFINITY, 0.9] {
        assert_eq!(
            stroke_pieces(
                &[],
                true,
                1.,
                StrokeOptions {
                    join: OffsetJoin::Miter { limit },
                    ..Default::default()
                }
            )
            .unwrap_err(),
            StrokeError::InvalidInput
        );
    }
    let p = [XY::new(0., 0.), XY::new(4., 0.)];
    assert_eq!(
        stroke_pieces(
            &p,
            false,
            1.,
            StrokeOptions {
                max_input_vertices: 1,
                ..Default::default()
            }
        )
        .unwrap_err(),
        StrokeError::BudgetExceeded
    );
    assert_eq!(
        stroke_pieces_with(&p, false, 1., StrokeOptions::default(), |n| n < 3).unwrap_err(),
        StrokeError::Cancelled
    );
}
#[test]
fn unrepresentable_width_and_impossible_arc_budget_are_errors() {
    let diagonal = [XY::new(0., 0.), XY::new(1e30, 1e30)];
    assert_eq!(
        stroke_pieces(&diagonal, false, 1., StrokeOptions::default()).unwrap_err(),
        StrokeError::NumericResolution
    );
    let p = [XY::new(1e30, 1e30), XY::new(2e30, 1e30)];
    assert_eq!(
        stroke_pieces(&p, false, 1., StrokeOptions::default()).unwrap_err(),
        StrokeError::NumericResolution
    );
    let p = [XY::new(0., 0.), XY::new(4., 0.)];
    assert_eq!(
        stroke_pieces(
            &p,
            false,
            1.,
            StrokeOptions {
                cap: OffsetCap::Round,
                arc_tolerance_m: 1e-100,
                ..Default::default()
            }
        )
        .unwrap_err(),
        StrokeError::BudgetExceeded
    );
}
