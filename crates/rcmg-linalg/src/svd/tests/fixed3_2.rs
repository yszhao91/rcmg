use crate::svd::SVD3;
use approx::assert_relative_eq;
use rcmg_core::{Mat3, XYZ};
fn element<T: rcmg_core::FloatScalar>(m: &Mat3<T>, r: usize, c: usize) -> T {
    let p = [m.x_axis, m.y_axis, m.z_axis][c];
    [p.x, p.y, p.z][r]
}
#[test]
fn test_svd_symmetric_matrix() {
    // 对称矩阵
    let matrix = Mat3::from_cols(
        XYZ::new(4.0, 1.0, 2.0),
        XYZ::new(1.0, 3.0, 1.0),
        XYZ::new(2.0, 1.0, 5.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();

    // 验证奇异值为正
    assert!(svd.singular_values.x > 0.0);
    assert!(svd.singular_values.y > 0.0);
    assert!(svd.singular_values.z > 0.0);

    // 验证奇异值降序排列
    assert!(svd.singular_values.x >= svd.singular_values.y);
    assert!(svd.singular_values.y >= svd.singular_values.z);
}

#[test]
fn test_svd_orthogonality() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 2.0, 3.0),
        XYZ::new(4.0, 5.0, 6.0),
        XYZ::new(7.0, 8.0, 10.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();

    // 验证 U 是正交矩阵（U^T * U = I）
    let u_identity = svd.u.transpose() * svd.u;
    assert_relative_eq!(u_identity.x_axis.x, 1.0, epsilon = 1e-5);
    assert_relative_eq!(u_identity.y_axis.y, 1.0, epsilon = 1e-5);
    assert_relative_eq!(u_identity.z_axis.z, 1.0, epsilon = 1e-5);

    // 验证 V 是正交矩阵（V^T * V = I）
    let v_identity = svd.v.transpose() * svd.v;
    assert_relative_eq!(v_identity.x_axis.x, 1.0, epsilon = 1e-5);
    assert_relative_eq!(v_identity.y_axis.y, 1.0, epsilon = 1e-5);
    assert_relative_eq!(v_identity.z_axis.z, 1.0, epsilon = 1e-5);
}

#[test]
fn test_svd_pseudo_inverse_rank_deficient() {
    // 秩为 2 的矩阵
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();
    let pinv = svd.pseudo_inverse(1e-6);

    // 验证 A * A^+ * A = A
    let reconstructed = matrix * pinv * matrix;
    for i in 0..3 {
        for j in 0..3 {
            let original = element(&matrix, i, j);
            let recon = element(&reconstructed, i, j);
            assert_relative_eq!(original, recon, epsilon = 1e-5);
        }
    }
}

#[test]
fn test_svd_numerical_stability() {
    // 测试数值稳定性：混合尺度矩阵
    let matrix = Mat3::from_cols(
        XYZ::new(1e-8, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1e8),
    );

    let svd = SVD3::decompose(matrix, 200, 1e-12).unwrap();

    // 验证奇异值正确
    assert!(svd.singular_values.x > 1e7); // 最大奇异值
    assert_relative_eq!(svd.singular_values.y, 1.0, epsilon = 1e-5);
    assert!(svd.singular_values.z < 1e-7); // 最小奇异值
}

#[test]
fn test_svd_convergence() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 2.0, 3.0),
        XYZ::new(4.0, 5.0, 6.0),
        XYZ::new(7.0, 8.0, 9.0),
    );

    // 测试不同迭代次数
    let svd1 = SVD3::decompose(matrix, 50, 1e-10).unwrap();
    let svd2 = SVD3::decompose(matrix, 100, 1e-10).unwrap();

    // 奇异值应该收敛到相同值
    assert_relative_eq!(
        svd1.singular_values.x,
        svd2.singular_values.x,
        epsilon = 1e-4
    );
    assert_relative_eq!(
        svd1.singular_values.y,
        svd2.singular_values.y,
        epsilon = 1e-4
    );
}

#[test]
fn test_svd_zero_matrix() {
    let matrix = Mat3::from_cols(
        XYZ::new(0.0_f32, 0.0, 0.0),
        XYZ::new(0.0_f32, 0.0, 0.0),
        XYZ::new(0.0_f32, 0.0, 0.0),
    );
    let svd = SVD3::decompose(matrix, 100, 1e-10_f32).unwrap();
    // 零矩阵的奇异值应该全为零
    assert!(svd.singular_values.x.abs() < 1e-6_f32);
    assert!(svd.singular_values.y.abs() < 1e-6_f32);
    assert!(svd.singular_values.z.abs() < 1e-6_f32);
}

#[test]
fn test_svd_near_singular() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0_f32, 0.0, 0.0),
        XYZ::new(0.0_f32, 1e-8, 0.0),
        XYZ::new(0.0_f32, 0.0, 1.0),
    );
    let svd = SVD3::decompose(matrix, 100, 1e-10_f32).unwrap();
    // 近奇异矩阵应该有一个很小的奇异值
    // 奇异值按降序排列，最小的在 z
    assert!(svd.singular_values.z < 1e-6_f32);
}
