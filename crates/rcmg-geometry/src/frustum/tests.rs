use super::*;

#[test]
fn identity_matrix_preserves_plane_offsets() {
    let frustum =
        Frustum::try_from_matrix_with_depth(Mat4::identity(), ClipDepthRange::NegativeOneToOne)
            .expect("单位矩阵应生成标准裁剪立方体");
    assert!(frustum.contains_point(Vec3::new(0.5, -0.5, 0.5)));
    assert!(!frustum.contains_point(Vec3::new(1.5, 0.0, 0.0)));
    assert!(!frustum.contains_point(Vec3::new(0.0, 0.0, -1.5)));
}

#[test]
fn zero_to_one_depth_rejects_negative_clip_z() {
    let frustum = Frustum::try_from_matrix_with_depth(Mat4::identity(), ClipDepthRange::ZeroToOne)
        .expect("单位矩阵应生成 WGPU 裁剪体");
    assert!(frustum.contains_point(Vec3::new(0.0, 0.0, 0.5)));
    assert!(!frustum.contains_point(Vec3::new(0.0, 0.0, -0.1)));
}

#[test]
fn aabb_and_sphere_tests_share_the_same_planes() {
    let frustum = Frustum::from_matrix(Mat4::identity());
    let inside = AABB::new(Vec3::splat(-0.5), Vec3::splat(0.5));
    let outside = AABB::new(Vec3::splat(2.0), Vec3::splat(3.0));
    assert!(frustum.intersects_aabb(&inside));
    assert!(!frustum.intersects_aabb(&outside));
    assert!(frustum.intersects_sphere(Vec3::ZERO, 0.5));
    assert!(!frustum.intersects_sphere(Vec3::splat(3.0), 0.25));
}

#[test]
fn degenerate_matrix_returns_structured_error() {
    let error = Frustum::try_from_matrix_with_depth(Mat4::zero(), ClipDepthRange::NegativeOneToOne)
        .expect_err("零矩阵不能生成视锥");
    assert_eq!(error.plane_index, 0);
    assert_eq!(error.code, "degenerate_normal");
}

#[test]
fn plane_classification_is_invariant_under_positive_scaling() {
    for scale in [1.0e-30, 1.0e-9, 1.0, 1.0e30] {
        let plane = plane_from_equation([0., 0., scale, 4.0e7 * scale], 4).unwrap();
        assert!(plane.distance_to_point(Vec3::new(0., 0., -39_999_980.)) > 0.);
        assert!(plane.distance_to_point(Vec3::new(0., 0., -40_000_020.)) < 0.);
    }
    assert_eq!(
        plane_from_equation([f32::MIN_POSITIVE, 0., 0., f32::MAX], 3)
            .unwrap_err()
            .code,
        "unrepresentable_distance"
    );
}
