use super::*;
use crate::features::Profile;
use rcmg_core::XYZ;

#[test]
fn different_section_sample_counts_are_resampled() {
    let result = loft::<f32>(LoftParams {
        profiles: vec![Profile::rectangle(2.0, 1.0), Profile::circle(0.5, 8)],
        closed: false,
    })
    .expect("不同采样数截面应自动对应");
    assert_eq!(result.vertices.len(), 16);
}

#[test]
fn reversed_and_shifted_seams_are_aligned() {
    let first = vec![
        XYZ::new(-1.0_f32, -1.0, 0.0), XYZ::new(1.0, -1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0), XYZ::new(-1.0, 1.0, 0.0),
    ];
    let second = vec![
        XYZ::new(1.0_f32, 1.0, 2.0), XYZ::new(1.0, -1.0, 2.0),
        XYZ::new(-1.0, -1.0, 2.0), XYZ::new(-1.0, 1.0, 2.0),
    ];
    let result = skin_surfaces(&[first, second], false).expect("反向接缝应自动校正");
    assert_eq!(result.vertices.len(), 8);
    assert!(!result.indices.is_empty());
}

#[test]
fn degenerate_sections_are_rejected() {
    let degenerate = vec![XYZ::new(0.0_f32, 0.0, 0.0); 3];
    let valid = Profile::rectangle(1.0, 1.0).points;
    assert_eq!(skin_surfaces(&[valid, degenerate], false), Err(LoftError::InvalidProfile));
}
