//! 只测长度资格分离；完整Source零手势0ID/nominal发布/下一L仍走原公开门。
use super::LineLengthPolicy as Policy;
use crate::direct_body_source::line::DirectBodyLineError as Error;
use rcmg_core::XYZ;

#[test]
fn new_gesture_resolution_does_not_delete_certified_positive_line_features() {
    let pair = [XYZ::ZERO, XYZ::new(2_f32.powi(-20), 0., 0.)];
    assert!(matches!(
        Policy::SourceResolution.certify(pair, 1e-5),
        Err(Error::DegenerateOrUncertainLine)
    ));
    assert!(Policy::RepresentedNonzero.certify(pair, 1e-5).is_ok());
    assert!(
        Policy::RepresentedNonzero
            .certify([pair[1], pair[0]], 1e-5)
            .is_ok()
    );
    assert!(
        Policy::SourceResolution
            .certify([XYZ::ZERO, XYZ::new(3., 0., 0.)], 1e-5)
            .is_ok()
    );
}

#[test]
fn zero_and_nonfinite_line_points_are_not_approved_by_the_nonzero_policy() {
    for policy in [Policy::SourceResolution, Policy::RepresentedNonzero] {
        for pair in [
            [XYZ::ZERO, XYZ::ZERO],
            [XYZ::new(-0., 0., 0.), XYZ::new(0., -0., 0.)],
            [XYZ::ZERO, XYZ::new(f32::NAN, 0., 0.)],
            [XYZ::ZERO, XYZ::new(f32::INFINITY, 0., 0.)],
        ] {
            assert!(matches!(
                policy.certify(pair, 1e-5),
                Err(Error::DegenerateOrUncertainLine)
            ));
        }
        for tolerance in [f32::NAN, f32::INFINITY, -1.] {
            assert!(matches!(
                policy.certify([XYZ::ZERO, XYZ::new(3., 0., 0.)], tolerance),
                Err(Error::DegenerateOrUncertainLine)
            ));
        }
    }
}

#[test]
fn true_subnormal_extent_is_positive_without_changing_residual_tolerance() {
    let tiny = f32::from_bits(1);
    for value in [tiny, -tiny] {
        let pair = [XYZ::ZERO, XYZ::new(value, 0., 0.)];
        assert!(Policy::RepresentedNonzero.certify(pair, 1e-5).is_ok());
        assert!(matches!(
            Policy::SourceResolution.certify(pair, 1e-5),
            Err(Error::DegenerateOrUncertainLine)
        ));
    }
    // 这里只授予几何长度>0，不授予曲线残差/间距/作者端点吸附资格；后者由原门独立认证。
}
