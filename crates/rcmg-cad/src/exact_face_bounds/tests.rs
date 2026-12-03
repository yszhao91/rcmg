use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use super::{FaceBounds, include_curve_bounds};

#[test]
fn quarter_circle_does_not_expand_to_a_full_circle_box() {
    let curve = CurveGeometry::CircularArc {
        center: XYZ::ZERO,
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 4.0,
        start_angle: 0.0,
        end_angle: core::f32::consts::FRAC_PI_2,
    };
    let mut bounds = None;
    include_curve_bounds(&mut bounds, &curve, (0.0, core::f32::consts::FRAC_PI_2))
        .expect("圆弧包围盒应可计算");
    let FaceBounds { minimum, maximum } = bounds.expect("圆弧应产生包围盒");
    assert!(minimum.x >= -1.0e-6 && minimum.y >= -1.0e-6);
    assert!((maximum.x - 4.0).abs() <= 1.0e-6);
    assert!((maximum.y - 4.0).abs() <= 1.0e-6);
}

#[test]
fn split_line_uses_only_its_authoritative_parameter_interval() {
    let curve = CurveGeometry::Line {
        start: XYZ::new(0.0, 0.0, 0.0),
        end: XYZ::new(10.0, 0.0, 0.0),
    };
    let mut bounds = None;
    include_curve_bounds(&mut bounds, &curve, (0.2, 0.3)).expect("直线包围盒应可计算");
    let FaceBounds { minimum, maximum } = bounds.expect("直线应产生包围盒");
    assert!((minimum.x - 2.0).abs() <= 1.0e-6);
    assert!((maximum.x - 3.0).abs() <= 1.0e-6);
}
