use super::*;
use crate::features::Profile;
use rcmg_core::XYZ;

#[test]
fn curved_path_uses_rotation_minimizing_frames() {
    let result = sweep(SweepParams {
        profile: Profile::rectangle(0.2, 0.2),
        path_points: vec![
            XYZ::new(0.0_f32, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
        ],
        twist: None,
        scale_start: 1.0,
        scale_end: 1.0,
    })
    .expect("折线路径扫掠应成功");
    assert_eq!(result.vertices.len(), 12);
    assert!(!result.indices.is_empty());
}

#[test]
fn invalid_path_and_parameters_are_rejected() {
    let profile = Profile::rectangle(1.0, 1.0);
    let duplicate_path = SweepParams {
        profile: profile.clone(),
        path_points: vec![XYZ::new(0.0_f32, 0.0, 0.0); 2],
        twist: None,
        scale_start: 1.0,
        scale_end: 1.0,
    };
    assert_eq!(sweep(duplicate_path), Err(SweepError::InvalidPathFrame));
    let zero_scale = SweepParams {
        profile,
        path_points: vec![XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0)],
        twist: None,
        scale_start: 0.0,
        scale_end: 1.0,
    };
    assert_eq!(sweep(zero_scale), Err(SweepError::InvalidParameter));
}

#[test]
fn pipe_rejects_degenerate_radius() {
    let path = [XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
    assert_eq!(pipe_sweep(&path, 0.0, 16), Err(SweepError::InvalidParameter));
}
