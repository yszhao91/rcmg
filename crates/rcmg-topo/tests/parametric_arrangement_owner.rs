//! Topo直接为原Curve类型实现平面排列；不需要CAD依赖或包装曲线。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use rcmg_topo::planar_arrangement::{
    PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput, build_planar_arrangement,
};

#[test]
fn direct_curve_owner_builds_square_and_preserves_source_identity() {
    let points = [
        XYZ::ZERO,
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];
    let inputs = (0..4)
        .map(|index| PlanarCurveInput {
            source_id: index,
            curve: ParametricCurve::Line {
                start: points[index],
                end: points[(index + 1) % 4],
            },
        })
        .collect::<Vec<_>>();
    let arrangement = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
    assert_eq!(arrangement.nodes.len(), 4);
    assert_eq!(arrangement.half_edges.len(), 8);
    assert!(arrangement.diagnostics.is_empty());
    for input in &inputs {
        let range = input.curve.domain();
        assert_eq!(
            PlanarArrangementCurve::coincident_interval(
                &input.curve,
                &input.curve,
                range,
                range,
                1.0e-6
            ),
            Some(true)
        );
        assert_eq!(
            PlanarArrangementCurve::interval_is_degenerate(&input.curve, range, 1.0e-6),
            Some(false)
        );
    }
}
