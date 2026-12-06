//! 原生f64解析闭合合同；长度均为m，参数t无量纲。
use rcmg_core::XYZ;
use rcmg_curve::{CircleArc, EllipseArc};

#[test]
fn full_circle_closes_at_native_f64_precision_across_meter_scales() {
    for radius_m in [1.0e-6_f64, 1.0, 1000.0] {
        let circle = CircleArc::full_circle(XYZ::ZERO, radius_m, XYZ::new(0.0, 0.0, 1.0));
        let gap_m = (circle.evaluate(1.0) - circle.evaluate(0.0)).length();
        assert!(
            gap_m <= radius_m * 16.0 * f64::EPSILON,
            "半径{radius_m}m的闭合误差{gap_m}m"
        );
    }
}

#[test]
fn full_ellipse_closes_at_native_f64_precision_across_meter_scales() {
    for major_m in [1.0e-6_f64, 1.0, 1000.0] {
        let ellipse =
            EllipseArc::full_ellipse(XYZ::ZERO, major_m, major_m * 0.5, XYZ::new(0.0, 0.0, 1.0));
        let gap_m = (ellipse.evaluate(1.0) - ellipse.evaluate(0.0)).length();
        assert!(
            gap_m <= major_m * 16.0 * f64::EPSILON,
            "长轴{major_m}m的闭合误差{gap_m}m"
        );
    }
}

#[test]
fn f32_full_arc_endpoint_angles_keep_original_bits() {
    let normal = XYZ::new(0.0_f32, 0.0, 1.0);
    let circle = CircleArc::full_circle(XYZ::ZERO, 1.0, normal);
    let ellipse = EllipseArc::full_ellipse(XYZ::ZERO, 2.0, 1.0, normal);
    let original = (2.0_f32 * core::f32::consts::PI).to_bits();
    assert_eq!(circle.end_angle.to_bits(), original);
    assert_eq!(ellipse.end_angle.to_bits(), original);
}
