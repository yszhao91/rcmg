//! 原adaptive_offset两意图与开闭/三维/尖点/数值失败加强回归。
use rcmg_core::XYZ;
use rcmg_curve::{
    OffsetDirection as Direction, OffsetError, PolylinePath, PolylinePathLimits,
    displace_polyline_turns as move_points,
};
fn path(points: &[XYZ<f64>]) -> PolylinePath<'_, f64> {
    PolylinePath::borrowed(points, 0., PolylinePathLimits::default()).unwrap()
}
#[test]
fn test_adaptive_offset() {
    let source = [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(1.5, 0.5, 0.),
        XYZ::new(2., 1., 0.),
    ];
    let p = path(&source);
    let out = move_points(&p, 0.1, 0.5, Direction::CrossTangent(XYZ::Z), 4, |_| true).unwrap();
    let turn = (2. - 2_f64.sqrt()).sqrt();
    let d = 0.1 * (1. + 0.5 * turn);
    let angle = core::f64::consts::PI / 8.;
    assert_eq!(out[0], XYZ::new(0., 0.1, 0.));
    assert!((out[1].x - (1. - d * angle.sin())).abs() < 1e-14);
    assert!((out[1].y - d * angle.cos()).abs() < 1e-14);
    assert!((out[2].x - (1.5 - 0.1 / 2_f64.sqrt())).abs() < 1e-14);
    assert!((out[3].y - (1. + 0.1 / 2_f64.sqrt())).abs() < 1e-14);
    assert_eq!(p.points_m(), &source);
}
#[test]
fn test_adaptive_offset_zero_curvature_factor() {
    let source = [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(2., 0., 0.),
    ];
    let out = move_points(
        &path(&source),
        0.1,
        0.,
        Direction::CrossTangent(XYZ::Z),
        3,
        |_| true,
    )
    .unwrap();
    assert_eq!(out, source.map(|p| XYZ::new(p.x, 0.1, 0.)));
}
#[test]
fn explicit_closed_endpoint_and_native_f32_keep_their_indices() {
    let source = [
        XYZ::new(0_f32, 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(0., 1., 0.),
        XYZ::new(0., 0., 0.),
    ];
    let p = PolylinePath::borrowed(&source, 0., PolylinePathLimits::default()).unwrap();
    let out = move_points(&p, 0.1, 1., Direction::CrossTangent(XYZ::Z), 5, |_| true).unwrap();
    let a = 0.1 * (1. + 2_f32.sqrt()) / 2_f32.sqrt();
    assert_eq!(out.first(), out.last());
    assert_eq!(out.len(), 5);
    assert!((out[0].x - a).abs() < 2e-6);
    assert!((out[2].y - (1. - a)).abs() < 2e-6);
}
#[test]
fn projected_reference_moves_in_three_dimensions() {
    let source = [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 1.),
        XYZ::new(2., 0., 2.),
    ];
    let a = 0.2 / 2_f64.sqrt();
    let out = move_points(
        &path(&source),
        0.2,
        0.,
        Direction::ProjectedReference(XYZ::Z),
        3,
        |_| true,
    )
    .unwrap();
    for (p, q) in out.iter().zip(source) {
        assert!((p.x - q.x + a).abs() < 1e-14);
        assert!((p.z - q.z - a).abs() < 1e-14);
        assert_eq!(p.y, q.y);
    }
}
#[test]
fn cusp_is_undefined_only_when_a_nonzero_displacement_is_requested() {
    let source = [XYZ::ZERO, XYZ::X, XYZ::ZERO];
    let p = path(&source);
    assert_eq!(
        move_points(&p, 0.1, 1., Direction::CrossTangent(XYZ::Z), 3, |_| true),
        Err(OffsetError::InvalidDirection)
    );
    assert_eq!(
        move_points(&p, 0., 1., Direction::CrossTangent(XYZ::Z), 3, |_| true).unwrap(),
        source
    );
}
#[test]
fn budgets_cancel_nonfinite_and_lost_motion_are_explicit() {
    let source = [XYZ::ZERO, XYZ::X];
    let p = path(&source);
    assert_eq!(
        move_points(&p, 0.1, 0., Direction::CrossTangent(XYZ::Z), 1, |_| true),
        Err(OffsetError::PointBudget)
    );
    assert_eq!(
        move_points(&p, 0.1, 0., Direction::CrossTangent(XYZ::Z), 2, |n| n < 2),
        Err(OffsetError::Cancelled)
    );
    assert_eq!(
        move_points(&p, f64::NAN, 0., Direction::CrossTangent(XYZ::Z), 2, |_| {
            true
        }),
        Err(OffsetError::InvalidOptions)
    );
    let huge = [XYZ::new(0., 1e20, 0.), XYZ::new(1., 1e20, 0.)];
    assert_eq!(
        move_points(
            &path(&huge),
            0.1,
            0.,
            Direction::CrossTangent(XYZ::Z),
            2,
            |_| true
        ),
        Err(OffsetError::NumericResolution)
    );
}
