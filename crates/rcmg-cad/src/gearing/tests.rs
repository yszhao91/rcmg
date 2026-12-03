//! 齿形方向、尺寸和曲线连续性的独立回归，不能只检查“闭合且有齿”。

use super::*;

fn standard(teeth: u32) -> SpurGearSpecification<f64> {
    SpurGearSpecification {
        module: 1.5,
        tooth_count: teeth,
        pressure_angle: 20.0_f64.to_radians(),
        profile_shift: 0.0,
        addendum_coefficient: 1.0,
        clearance_coefficient: 0.25,
    }
}

#[test]
fn product_gears_derive_real_pitch_and_center_distance() {
    let input = standard(20).dimensions().unwrap();
    let output = standard(60).dimensions().unwrap();
    assert!((input.pitch_radius - 15.0).abs() < 1.0e-12);
    assert!((output.pitch_radius - 45.0).abs() < 1.0e-12);
    assert!((input.pitch_radius + output.pitch_radius - 60.0).abs() < 1.0e-12);
    assert!(!input.undercut_risk);
    assert!(!output.undercut_risk);
}

#[test]
fn tooth_flanks_are_mirrored_and_meet_the_addendum_circle() {
    let gear = standard(20);
    let dimensions = gear.dimensions().unwrap();
    let flanks = gear.tooth_flanks(3).unwrap();
    assert_eq!(flanks.counter_clockwise.len(), 3);
    for (left, right) in flanks.counter_clockwise.iter().zip(&flanks.clockwise) {
        for (a, b) in left.control_points.iter().zip(right.control_points) {
            assert!((a[0] - b[0]).abs() < 1.0e-12);
            assert!((a[1] + b[1]).abs() < 1.0e-12);
        }
    }
    let tip = flanks.counter_clockwise[2].control_points[3];
    assert!((tip[0].hypot(tip[1]) - dimensions.addendum_radius).abs() < 1.0e-10);
}

#[test]
fn reports_standard_undercut_risk() {
    assert!(standard(12).dimensions().unwrap().undercut_risk);
    assert_eq!(
        standard(20).tooth_flanks(0),
        Err(SpurGearError::InvalidSegmentCount)
    );
}

#[test]
fn external_tooth_thickness_decreases_toward_tip_across_specifications() {
    for teeth in [12, 20, 37, 60, 97] {
        for pressure in [14.5_f64, 20.0, 25.0] {
            for shift in [-0.2, 0.0, 0.4] {
                let mut gear = standard(teeth);
                gear.pressure_angle = pressure.to_radians();
                gear.profile_shift = shift;
                let dimensions = gear.dimensions().unwrap();
                let flanks = gear.tooth_flanks(4).unwrap();
                let start = flanks.counter_clockwise[0].control_points[0];
                let tip = flanks.counter_clockwise.last().unwrap().control_points[3];
                let start_angle = start[1].atan2(start[0]);
                let tip_angle = tip[1].atan2(tip[0]);
                assert!(
                    tip_angle > 0.0 && tip_angle < start_angle,
                    "外齿轮不能形成齿顶宽于齿根的倒齿: {gear:?}"
                );
                // 独立解析齿厚关系验证末端，不从生成结果反推预期。
                let alpha_tip = (dimensions.base_radius / dimensions.addendum_radius).acos();
                let expected = dimensions.half_tooth_thickness_angle + gear.pressure_angle.tan()
                    - gear.pressure_angle
                    - (alpha_tip.tan() - alpha_tip);
                assert!((tip_angle - expected).abs() < 1.0e-12);
            }
        }
    }
}

#[test]
fn flank_pitch_thickness_and_tangent_follow_external_involute() {
    for teeth in [20, 37, 60] {
        let gear = standard(teeth);
        let d = gear.dimensions().unwrap();
        let curve = Involute::from_radii(d.base_radius, d.base_radius, d.addendum_radius).unwrap();
        let pitch = gear.pressure_angle.tan();
        let rotation = d.half_tooth_thickness_angle + pitch - pitch.atan();
        let point = transform(curve.evaluate(pitch), rotation, false);
        assert!((point[1].atan2(point[0]) - d.half_tooth_thickness_angle).abs() < 1.0e-12);
        let tangent = transform(curve.derivative_at(pitch), rotation, false);
        assert!(point[0] * tangent[1] - point[1] * tangent[0] < 0.0);
    }
}
