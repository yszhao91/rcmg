extern crate alloc;
use super::*;
use alloc::vec;
use alloc::vec::Vec;
use rcmg_core::XYZ;

#[test]
fn test_icp_identity() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    ];

    let result = icp(&points, &points, 50, 1e-6);

    assert!(result.error < 1e-4);
    assert!(result.iterations < 5);
}

#[test]
fn test_icp_translation() {
    let source = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    ];

    let target: Vec<XYZ<f32>> = source
        .iter()
        .map(|&p| p + XYZ::new(1.0, 2.0, 3.0))
        .collect();

    let result = icp(&source, &target, 50, 1e-6);

    assert!(result.error < 0.1);

    // 验证变换后的点接近目标
    for (i, &s) in source.iter().enumerate() {
        let transformed = transform_point(&result.transform, s);
        let dist = (transformed - target[i]).length();
        assert!(dist < 0.2);
    }
}

#[test]
fn test_find_correspondences() {
    let source = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

    let target = vec![XYZ::new(0.1, 0.0, 0.0), XYZ::new(1.1, 0.0, 0.0)];

    let corr = find_correspondences(&source, &target);

    assert_eq!(corr.len(), 2);
    assert!((corr[0].target - XYZ::new(0.1, 0.0, 0.0)).length() < 1e-6);
    assert!((corr[1].target - XYZ::new(1.1, 0.0, 0.0)).length() < 1e-6);
}

#[test]
fn nearest_ties_keep_the_first_target_identity() {
    let source = [XYZ::new(0.0, 0.0, 0.0)];
    let target = [XYZ::new(1.0, 0.0, 0.0), XYZ::new(-1.0, 0.0, 0.0)];
    let pairs = find_correspondences(&source, &target);
    assert_eq!(pairs[0].target, target[0]);
}
