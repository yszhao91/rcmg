use super::*;
use rcmg_core::XYZ;

#[test]
fn concave_extrude_uses_shared_triangulation() {
    let profile = Profile::new(vec![
        XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0), XYZ::new(1.0, 0.5, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ]);
    let result = try_extrude(&profile, 1.0).expect("凹轮廓拉伸应成功");
    assert_eq!(result.vertices.len(), 10);
    assert_eq!(result.indices.len(), 48);
}

#[test]
fn arbitrary_axis_revolve_is_supported() {
    let result = try_revolve(RevolveParams {
        profile: Profile::new(vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 1.0)]),
        axis_origin: XYZ::new(0.0, 0.0, 0.0),
        axis_direction: XYZ::new(0.0, 0.0, 1.0),
        angle: core::f32::consts::PI,
        segments: 16,
        close_profile: false,
    }).expect("任意轴旋转应成功");
    assert_eq!(result.vertices.len(), 34);
}

#[test]
fn invalid_generated_features_return_errors() {
    assert_eq!(try_extrude(&Profile::new(Vec::new()), 1.0), Err(ExtrudeError::InvalidProfile));
    assert!(try_revolve(RevolveParams {
        profile: Profile::rectangle(1.0, 1.0),
        axis_origin: XYZ::new(0.0, 0.0, 0.0),
        axis_direction: XYZ::new(0.0, 0.0, 0.0),
        angle: 1.0,
        segments: 8,
        close_profile: true,
    }).is_err());
}
