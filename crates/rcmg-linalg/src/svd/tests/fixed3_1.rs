use crate::svd::SVD3;
use approx::assert_relative_eq;
use rcmg_core::{Mat3, XYZ};
fn element<T: rcmg_core::FloatScalar>(m: &Mat3<T>, r: usize, c: usize) -> T {
    let p = [m.x_axis, m.y_axis, m.z_axis][c];
    [p.x, p.y, p.z][r]
}
#[test]
fn test_svd_diagonal_matrix() {
    let matrix = Mat3::from_cols(
        XYZ::new(3.0, 0.0, 0.0),
        XYZ::new(0.0, 2.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();

    // 奇异值应该是 3, 2, 1（降序）
    assert_relative_eq!(svd.singular_values.x, 3.0, epsilon = 1e-6);
    assert_relative_eq!(svd.singular_values.y, 2.0, epsilon = 1e-6);
    assert_relative_eq!(svd.singular_values.z, 1.0, epsilon = 1e-6);
}

#[test]
fn test_svd_reconstruction() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 2.0, 3.0),
        XYZ::new(4.0, 5.0, 6.0),
        XYZ::new(7.0, 8.0, 9.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();

    // 重构矩阵：A = U * Σ * V^T
    let sigma = Mat3::from_cols(
        XYZ::new(svd.singular_values.x, 0.0, 0.0),
        XYZ::new(0.0, svd.singular_values.y, 0.0),
        XYZ::new(0.0, 0.0, svd.singular_values.z),
    );

    let reconstructed = svd.u * sigma * svd.v.transpose();

    // 验证重构误差
    for i in 0..3 {
        for j in 0..3 {
            let original = element(&matrix, i, j);
            let recon = element(&reconstructed, i, j);
            assert_relative_eq!(original, recon, epsilon = 1e-5);
        }
    }
}

#[test]
fn test_svd_rank() {
    // 秩为 2 的矩阵
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 2.0, 3.0),
        XYZ::new(2.0, 4.0, 6.0),
        XYZ::new(0.0, 0.0, 1.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();
    let rank = svd.rank(1e-6);

    assert_eq!(rank, 2);
}

#[test]
fn test_pseudo_inverse() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 2.0, 0.0),
        XYZ::new(0.0, 0.0, 3.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();
    let pinv = svd.pseudo_inverse(1e-10);

    // 对于可逆矩阵，伪逆 = 逆矩阵
    let expected = Mat3::from_cols(
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 0.5, 0.0),
        XYZ::new(0.0, 0.0, 1.0 / 3.0),
    );

    for i in 0..3 {
        for j in 0..3 {
            let actual = element(&pinv, i, j);
            let exp = element(&expected, i, j);
            assert_relative_eq!(actual, exp, epsilon = 1e-6);
        }
    }
}

#[test]
fn test_svd_identity_matrix() {
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();

    // 单位矩阵的奇异值都是 1
    assert_relative_eq!(svd.singular_values.x, 1.0, epsilon = 1e-6);
    assert_relative_eq!(svd.singular_values.y, 1.0, epsilon = 1e-6);
    assert_relative_eq!(svd.singular_values.z, 1.0, epsilon = 1e-6);

    // 秩为 3
    assert_eq!(svd.rank(1e-6), 3);
}

#[test]
fn test_svd_rank_deficient() {
    // 秩为 1 的矩阵（所有列都是第一列的倍数）
    let matrix = Mat3::from_cols(
        XYZ::new(1.0, 2.0, 3.0),
        XYZ::new(2.0, 4.0, 6.0),
        XYZ::new(3.0, 6.0, 9.0),
    );

    let svd = SVD3::decompose(matrix, 100, 1e-10).unwrap();
    let rank = svd.rank(1e-5);

    assert_eq!(rank, 1);
}

#[test]
fn test_svd_condition_number() {
    // 良态矩阵（条件数接近 1）
    let well_conditioned = Mat3::from_cols(
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    );

    let svd = SVD3::decompose(well_conditioned, 100, 1e-10).unwrap();
    let cond = svd.condition_number();
    assert_relative_eq!(cond, 1.0, epsilon = 1e-5);

    // 病态矩阵（条件数很大）
    let ill_conditioned = Mat3::from_cols(
        XYZ::new(1e6, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1e-6),
    );

    let svd2 = SVD3::decompose(ill_conditioned, 100, 1e-10).unwrap();
    let cond2 = svd2.condition_number();
    assert!(cond2 > 1e10); // 条件数应该非常大
}
