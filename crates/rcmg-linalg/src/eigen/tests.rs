use crate::eigen::Eigen3;
use approx::assert_relative_eq;
use rcmg_core::{Mat3, XYZ};

#[test]
fn test_eigen_identity() {
    let identity = Mat3::from_cols(
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    );

    let eigen = Eigen3::new_symmetric(identity, 100, 1e-10);

    // 单位矩阵的特征值都是 1
    assert_relative_eq!(eigen.eigenvalues.x, 1.0, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.y, 1.0, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.z, 1.0, epsilon = 1e-6);
}

#[test]
fn test_eigen_diagonal() {
    let diagonal = Mat3::from_cols(
        XYZ::new(3.0, 0.0, 0.0),
        XYZ::new(0.0, 2.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    );

    let eigen = Eigen3::new_symmetric(diagonal, 100, 1e-10).sort_descending();

    // 对角矩阵的特征值就是对角线元素
    assert_relative_eq!(eigen.eigenvalues.x, 3.0, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.y, 2.0, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.z, 1.0, epsilon = 1e-6);
}

#[test]
fn test_eigen_symmetric() {
    // 对称矩阵
    let symmetric = Mat3::from_cols(
        XYZ::new(4.0, 1.0, 2.0),
        XYZ::new(1.0, 3.0, 1.0),
        XYZ::new(2.0, 1.0, 5.0),
    );

    let eigen = Eigen3::new_symmetric(symmetric, 100, 1e-10);

    // 验证 A * v = λ * v
    for i in 0..3 {
        let eigenvector = match i {
            0 => eigen.eigenvectors.x_axis,
            1 => eigen.eigenvectors.y_axis,
            _ => eigen.eigenvectors.z_axis,
        };
        let eigenvalue = match i {
            0 => eigen.eigenvalues.x,
            1 => eigen.eigenvalues.y,
            _ => eigen.eigenvalues.z,
        };

        let av = symmetric * eigenvector;
        let lv = XYZ::new(
            eigenvalue * eigenvector.x,
            eigenvalue * eigenvector.y,
            eigenvalue * eigenvector.z,
        );

        assert_relative_eq!(av.x, lv.x, epsilon = 1e-4);
        assert_relative_eq!(av.y, lv.y, epsilon = 1e-4);
        assert_relative_eq!(av.z, lv.z, epsilon = 1e-4);
    }
}

#[test]
fn test_eigenvectors_orthogonal() {
    let symmetric = Mat3::from_cols(
        XYZ::new(4.0, 1.0, 2.0),
        XYZ::new(1.0, 3.0, 1.0),
        XYZ::new(2.0, 1.0, 5.0),
    );

    let eigen = Eigen3::new_symmetric(symmetric, 100, 1e-10);

    // 验证特征向量正交
    let v1 = eigen.eigenvectors.x_axis;
    let v2 = eigen.eigenvectors.y_axis;
    let v3 = eigen.eigenvectors.z_axis;

    let dot12 = v1.x * v2.x + v1.y * v2.y + v1.z * v2.z;
    let dot13 = v1.x * v3.x + v1.y * v3.y + v1.z * v3.z;
    let dot23 = v2.x * v3.x + v2.y * v3.y + v2.z * v3.z;

    assert_relative_eq!(dot12, 0.0, epsilon = 1e-4);
    assert_relative_eq!(dot13, 0.0, epsilon = 1e-4);
    assert_relative_eq!(dot23, 0.0, epsilon = 1e-4);
}

// ========== 边界条件测试 ==========

#[test]
fn test_identity_matrix_eigenvalues() {
    let identity = Mat3::identity();
    let eigen = Eigen3::new_symmetric(identity, 100, 1e-10);

    // 单位矩阵的特征值都是 1
    assert_relative_eq!(eigen.eigenvalues.x, 1.0, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.y, 1.0, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.z, 1.0, epsilon = 1e-6);
}

#[test]
fn test_zero_matrix_eigenvalues() {
    let zero = Mat3::<f32>::zero();
    let eigen = Eigen3::new_symmetric(zero, 100, 1e-10);

    // 合法零矩阵必须给出有限零谱。
    assert!(eigen.eigenvalues.x.abs() < 1e-6);
    assert!(eigen.eigenvalues.y.abs() < 1e-6);
    assert!(eigen.eigenvalues.z.abs() < 1e-6);
}

#[test]
fn test_diagonal_matrix_eigenvalues() {
    let diagonal = Mat3::from_cols(
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(0.0, 3.0, 0.0),
        XYZ::new(0.0, 0.0, 5.0),
    );

    let eigen = Eigen3::new_symmetric(diagonal, 100, 1e-10);

    // 对角矩阵的特征值就是对角元素
    let mut eigenvalues = [
        eigen.eigenvalues.x,
        eigen.eigenvalues.y,
        eigen.eigenvalues.z,
    ];
    eigenvalues.sort_by(|a, b| a.partial_cmp(b).unwrap());

    assert_relative_eq!(eigenvalues[0], 2.0, epsilon = 1e-6);
    assert_relative_eq!(eigenvalues[1], 3.0, epsilon = 1e-6);
    assert_relative_eq!(eigenvalues[2], 5.0, epsilon = 1e-6);
}

#[test]
fn test_eigenvectors_normalized() {
    let symmetric = Mat3::<f64>::from_cols(
        XYZ::new(4.0, 1.0, 2.0),
        XYZ::new(1.0, 3.0, 1.0),
        XYZ::new(2.0, 1.0, 5.0),
    );

    let eigen = Eigen3::new_symmetric(symmetric, 100, 1e-10);

    // 验证特征向量归一化
    let v1 = eigen.eigenvectors.x_axis;
    let v2 = eigen.eigenvectors.y_axis;
    let v3 = eigen.eigenvectors.z_axis;

    let len1 = (v1.x * v1.x + v1.y * v1.y + v1.z * v1.z).sqrt();
    let len2 = (v2.x * v2.x + v2.y * v2.y + v2.z * v2.z).sqrt();
    let len3 = (v3.x * v3.x + v3.y * v3.y + v3.z * v3.z).sqrt();

    assert_relative_eq!(len1, 1.0, epsilon = 1e-6);
    assert_relative_eq!(len2, 1.0, epsilon = 1e-6);
    assert_relative_eq!(len3, 1.0, epsilon = 1e-6);
}

#[test]
fn test_scaled_matrix_eigenvalues() {
    let base = Mat3::from_cols(
        XYZ::new(4.0, 1.0, 2.0),
        XYZ::new(1.0, 3.0, 1.0),
        XYZ::new(2.0, 1.0, 5.0),
    );

    let eigen_base = Eigen3::new_symmetric(base, 100, 1e-10);

    // 矩阵乘以标量，特征值也乘以标量
    let scaled = Mat3::from_cols(
        XYZ::new(8.0, 2.0, 4.0),
        XYZ::new(2.0, 6.0, 2.0),
        XYZ::new(4.0, 2.0, 10.0),
    );

    let eigen_scaled = Eigen3::new_symmetric(scaled, 100, 1e-10);

    assert_relative_eq!(
        eigen_scaled.eigenvalues.x,
        2.0 * eigen_base.eigenvalues.x,
        epsilon = 1e-4
    );
    assert_relative_eq!(
        eigen_scaled.eigenvalues.y,
        2.0 * eigen_base.eigenvalues.y,
        epsilon = 1e-4
    );
    assert_relative_eq!(
        eigen_scaled.eigenvalues.z,
        2.0 * eigen_base.eigenvalues.z,
        epsilon = 1e-4
    );
}

#[test]
fn test_near_zero_matrix() {
    let matrix = Mat3::from_cols(
        XYZ::new(1e-10_f32, 0.0, 0.0),
        XYZ::new(0.0, 1e-10_f32, 0.0),
        XYZ::new(0.0, 0.0, 1e-10_f32),
    );
    let eigen = Eigen3::new_symmetric(matrix, 100, 1e-12_f32);
    // 近零矩阵的特征值应该接近零
    assert!(eigen.eigenvalues.x.abs() < 1e-8_f32);
    assert!(eigen.eigenvalues.y.abs() < 1e-8_f32);
    assert!(eigen.eigenvalues.z.abs() < 1e-8_f32);
}

#[test]
fn test_max_iterations_reached() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0_f32, 0.1, 0.1),
        XYZ::new(0.1_f32, 2.0, 0.1),
        XYZ::new(0.1_f32, 0.1, 3.0),
    );
    // 使用很少的迭代次数
    let result = Eigen3::try_new_symmetric(matrix, 1, 1e-10_f32);
    assert!(matches!(result, Err(crate::SpectralError::NoConvergence)));
}

#[test]
fn test_large_tolerance() {
    let matrix = Mat3::from_cols(
        XYZ::new(4.0_f32, 1.0, 2.0),
        XYZ::new(1.0_f32, 3.0, 1.0),
        XYZ::new(2.0_f32, 1.0, 5.0),
    );
    let eigen = Eigen3::new_symmetric(matrix, 100, 1e-2_f32);
    // 大容差应该更快收敛
    assert!(eigen.eigenvalues.x.is_finite());
    assert!(eigen.eigenvalues.y.is_finite());
    assert!(eigen.eigenvalues.z.is_finite());
}

#[test]
fn test_negative_eigenvalues() {
    let matrix = Mat3::from_cols(
        XYZ::new(-2.0_f32, 0.0, 0.0),
        XYZ::new(0.0_f32, -3.0, 0.0),
        XYZ::new(0.0_f32, 0.0, -1.0),
    );
    let eigen = Eigen3::new_symmetric(matrix, 100, 1e-10_f32);
    // 负特征值应该被正确计算
    assert!(eigen.eigenvalues.x < 0.0_f32);
    assert!(eigen.eigenvalues.y < 0.0_f32);
    assert!(eigen.eigenvalues.z < 0.0_f32);
}

#[test]
fn test_repeated_eigenvalues() {
    let matrix = Mat3::from_cols(
        XYZ::new(2.0_f32, 0.0, 0.0),
        XYZ::new(0.0_f32, 2.0, 0.0),
        XYZ::new(0.0_f32, 0.0, 3.0),
    );
    let eigen = Eigen3::new_symmetric(matrix, 100, 1e-10_f32);
    // 重复特征值应该被正确识别
    assert_relative_eq!(eigen.eigenvalues.x, 2.0_f32, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.y, 2.0_f32, epsilon = 1e-6);
    assert_relative_eq!(eigen.eigenvalues.z, 3.0_f32, epsilon = 1e-6);
}

#[test]
fn test_eigenvector_span() {
    let matrix = Mat3::from_cols(
        XYZ::new(4.0_f32, 1.0, 2.0),
        XYZ::new(1.0_f32, 3.0, 1.0),
        XYZ::new(2.0_f32, 1.0, 5.0),
    );
    let eigen = Eigen3::new_symmetric(matrix, 100, 1e-10_f32);
    // 特征向量应该线性无关（行列式非零）
    let det: f32 = eigen.eigenvectors.determinant();
    assert!(det.abs() > 1e-6_f32);
}
