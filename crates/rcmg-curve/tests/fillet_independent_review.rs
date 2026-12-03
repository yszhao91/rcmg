//! 独立圆角验收：解析正交基、端点边界和实际弦误差，不复写构造公式。

use rcmg_core::XYZ;
use rcmg_curve::fillet::constant_fillet;

#[test]
fn rotated_right_angles_keep_public_arc_frame_and_tangents() {
    let normals = [
        XYZ::X,
        -XYZ::X,
        XYZ::Y,
        -XYZ::Y,
        XYZ::Z,
        -XYZ::Z,
        XYZ::new(1.0_f64, 2.0, 3.0).normalize(),
        XYZ::new(-3.0_f64, 2.0, -1.0).normalize(),
    ];
    let corner = XYZ::new(7.0_f64, -11.0, 3.0);
    for normal in normals {
        let reference = if normal.z.abs() > 0.8 { XYZ::Y } else { XYZ::Z };
        let incoming = reference.cross(normal).normalize();
        let outgoing = normal.cross(incoming);
        let radius = 0.25;
        let fillet = constant_fillet(
            corner - incoming * 10.0,
            corner,
            corner + outgoing * 10.0,
            radius,
        )
        .unwrap()
        .unwrap();
        let center = corner - incoming * radius + outgoing * radius;
        assert!((fillet.arc.center - center).length() < 2e-14);
        assert!((fillet.arc.evaluate(0.0) - fillet.start).length() < 2e-14);
        assert!((fillet.arc.evaluate(1.0) - fillet.end).length() < 2e-14);
        assert!((fillet.arc.tangent(0.0) - incoming).length() < 2e-13);
        assert!((fillet.arc.tangent(1.0) - outgoing).length() < 2e-13);
        assert!(fillet.arc.normal.dot(normal) > 1.0 - 2e-14);
    }
}

#[test]
fn analytic_endpoint_fit_is_not_rejected_by_roundoff() {
    // 单位等腰三角形的相切圆：r = tan(夹角 / 2)，两切点都恰在邻边端点。
    // 允许浮点舍入，不允许把可表达的最大内切半径报成几何越界。
    for degrees in [20.0_f64, 30.0, 60.0, 100.0, 135.0, 170.0] {
        let angle = degrees.to_radians();
        let first = XYZ::X;
        let last = XYZ::new(angle.cos(), angle.sin(), 0.0);
        let radius = (angle * 0.5).tan();
        let result = constant_fillet(first, XYZ::ZERO, last, radius);
        let fillet = result
            .unwrap_or_else(|error| panic!("{degrees} 度最大相切半径被误拒绝：{error:?}"))
            .unwrap();
        assert!((fillet.start - first).length() < 2e-14);
        assert!((fillet.end - last).length() < 2e-14);
    }
}

#[test]
fn sampled_chord_error_matches_requested_length_tolerance() {
    let corner = XYZ::new(8.0_f64, -4.0, 2.0);
    let fillet = constant_fillet(
        corner + XYZ::new(-4.0, -4.0, 0.0),
        corner,
        corner + XYZ::new(-4.0, 4.0, 0.0),
        0.7,
    )
    .unwrap()
    .unwrap();
    let tolerance = 1e-7;
    let samples = fillet.sample_with_tolerance(tolerance, 4096).unwrap();
    for chord in samples.windows(2) {
        let midpoint = (chord[0] + chord[1]) * 0.5;
        let distance_to_circle = ((midpoint - fillet.arc.center).length() - 0.7).abs();
        assert!(distance_to_circle <= tolerance + 2e-14);
    }
}
