use crate::svd::SVD3;
use approx::assert_relative_eq;
use rcmg_core::{Mat3, XYZ};
#[test]
fn test_svd_max_iterations() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0_f32, 2.0, 3.0),
        XYZ::new(4.0_f32, 5.0, 6.0),
        XYZ::new(7.0_f32, 8.0, 9.0),
    );
    // 使用很少的迭代次数
    let svd = SVD3::decompose(matrix, 1, 1e-10_f32);
    // 不足预算不能冒充已完成分解。
    assert!(svd.is_none());
}

#[test]
fn test_svd_large_tolerance() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0_f32, 2.0, 3.0),
        XYZ::new(4.0_f32, 5.0, 6.0),
        XYZ::new(7.0_f32, 8.0, 10.0),
    );
    let svd = SVD3::decompose(matrix, 100, 1e-2_f32).unwrap();
    // 大容差应该更快收敛
    assert!(svd.singular_values.x > 0.0_f32);
}

#[test]
fn test_svd_negative_entries() {
    let matrix = Mat3::from_cols(
        XYZ::new(-1.0_f32, -2.0, -3.0),
        XYZ::new(-4.0_f32, -5.0, -6.0),
        XYZ::new(-7.0_f32, -8.0, -9.0),
    );
    let svd = SVD3::decompose(matrix, 100, 1e-10_f32).unwrap();
    // 奇异值应该是非负的
    assert!(svd.singular_values.x >= 0.0_f32);
    assert!(svd.singular_values.y >= 0.0_f32);
    assert!(svd.singular_values.z >= 0.0_f32);
}

#[test]
fn test_svd_u_orthogonality() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0_f32, 2.0, 3.0),
        XYZ::new(4.0_f32, 5.0, 6.0),
        XYZ::new(7.0_f32, 8.0, 10.0),
    );
    let svd = SVD3::decompose(matrix, 100, 1e-10_f32).unwrap();
    // U 应该是正交矩阵，U^T * U = I
    let u_t = svd.u.transpose();
    let product = svd.u * u_t;
    let identity = Mat3::identity();
    // 检查对角线元素接近 1
    assert_relative_eq!(product.x_axis.x, identity.x_axis.x, epsilon = 1e-4);
    assert_relative_eq!(product.y_axis.y, identity.y_axis.y, epsilon = 1e-4);
    assert_relative_eq!(product.z_axis.z, identity.z_axis.z, epsilon = 1e-4);
}

#[test]
fn test_svd_v_orthogonality() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0_f32, 2.0, 3.0),
        XYZ::new(4.0_f32, 5.0, 6.0),
        XYZ::new(7.0_f32, 8.0, 10.0),
    );
    let svd = SVD3::decompose(matrix, 100, 1e-10_f32).unwrap();
    // V 应该是正交矩阵，V^T * V = I
    let v_t = svd.v.transpose();
    let product = svd.v * v_t;
    let identity = Mat3::identity();
    // 检查对角线元素接近 1
    assert_relative_eq!(product.x_axis.x, identity.x_axis.x, epsilon = 1e-4);
    assert_relative_eq!(product.y_axis.y, identity.y_axis.y, epsilon = 1e-4);
    assert_relative_eq!(product.z_axis.z, identity.z_axis.z, epsilon = 1e-4);
}
