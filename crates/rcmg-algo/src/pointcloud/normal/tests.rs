extern crate alloc;
use super::*;
use alloc::vec::Vec;
use rcmg_core::XYZ;

#[test]
fn test_estimate_normal_pca_plane() {
    // 创建一个平面（z = 0）
    let neighbors = alloc::vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
    ];

    let normal = estimate_normal_pca(XYZ::new(0.5, 0.5, 0.0), &neighbors).unwrap();

    // 法线应该接近 (0, 0, 1) 或 (0, 0, -1)
    assert!(
        (normal.z.abs() - 1.0).abs() < 0.1,
        "Normal z component should be close to ±1, got {:?}",
        normal
    );
}

#[test]
fn test_estimate_normal_pca_insufficient_points() {
    let neighbors = alloc::vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
    let normal = estimate_normal_pca(XYZ::new(0.0, 0.0, 0.0), &neighbors);
    assert!(normal.is_none());
}

#[test]
fn test_estimate_normals_knn() {
    // 创建一个简单的平面点云
    let mut points = Vec::new();
    for i in 0..5 {
        for j in 0..5 {
            points.push(XYZ::new(i as f32, j as f32, 0.0));
        }
    }

    let normals = estimate_normals_knn(&points, 4);
    assert_eq!(normals.len(), points.len());

    // 检查法线是否归一化
    for normal in &normals {
        let len = normal.length();
        assert!((len - 1.0).abs() < 0.1, "Normal should be normalized");
    }
}

#[test]
fn test_estimate_normals_radius() {
    let points = alloc::vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
    ];

    let normals = estimate_normals_radius(&points, 2.0);
    assert_eq!(normals.len(), points.len());
}

#[test]
fn test_orient_normals_towards_viewpoint() {
    let normals = alloc::vec![XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 0.0, -1.0),];
    let points = alloc::vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0)];
    let viewpoint = XYZ::new(0.0, 0.0, 10.0);

    let oriented = orient_normals_towards_viewpoint(&normals, viewpoint, &points);

    // 所有法线应该朝向视点
    for (i, &normal) in oriented.iter().enumerate() {
        let to_viewpoint = viewpoint - points[i];
        assert!(
            normal.dot(to_viewpoint) >= 0.0,
            "Normal should point towards viewpoint"
        );
    }
}
