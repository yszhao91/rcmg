use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use super::curve_interval_has_extent;

#[test]
fn brep_micro_interval_cannot_become_a_reusable_edge() {
    let curve = CurveGeometry::Line {
        start: XYZ::ZERO,
        end: XYZ::new(1.437_552_2, 0.0, 0.0),
    };

    assert!(!curve_interval_has_extent(
        &curve,
        (0.999_997_6, 1.0),
        1.0e-5,
    ));
    assert!(curve_interval_has_extent(&curve, (0.25, 0.75), 1.0e-5));
}
