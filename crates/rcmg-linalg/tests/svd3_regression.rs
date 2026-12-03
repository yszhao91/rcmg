//! 固定分解的独立解析合同；重建、谱与正交性必须同时成立。
use rcmg_core::{Mat3, XYZ};
use rcmg_linalg::{Eigen3, SVD3};

fn diagonal(a: f64, b: f64, c: f64) -> Mat3<f64> {
    Mat3::from_cols(
        XYZ::new(a, 0.0, 0.0),
        XYZ::new(0.0, b, 0.0),
        XYZ::new(0.0, 0.0, c),
    )
}

fn coupled() -> Mat3<f64> {
    // 二阶块的解析特征值为 1±0.5，均为正；第三轴奇异值为2。
    Mat3::from_cols(
        XYZ::new(1.0, 0.5, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 2.0),
    )
}

fn values(matrix: Mat3<f64>) -> [f64; 9] {
    [
        matrix.x_axis.x,
        matrix.x_axis.y,
        matrix.x_axis.z,
        matrix.y_axis.x,
        matrix.y_axis.y,
        matrix.y_axis.z,
        matrix.z_axis.x,
        matrix.z_axis.y,
        matrix.z_axis.z,
    ]
}

fn matrix_close(actual: Mat3<f64>, expected: Mat3<f64>, tolerance: f64) {
    for (actual, expected) in values(actual).into_iter().zip(values(expected)) {
        assert!(
            actual.is_finite() && (actual - expected).abs() <= tolerance,
            "actual={actual}, expected={expected}, tolerance={tolerance}"
        );
    }
}

fn assert_orthogonal(matrix: Mat3<f64>) {
    matrix_close(matrix.transpose() * matrix, Mat3::identity(), 2e-10);
}

#[test]
fn equal_gram_diagonals_preserve_the_analytic_singular_spectrum() {
    let svd = SVD3::decompose(coupled(), 100, 1e-12).unwrap();
    for (actual, expected) in [
        svd.singular_values.x,
        svd.singular_values.y,
        svd.singular_values.z,
    ]
    .into_iter()
    .zip([2.0, 1.5, 0.5])
    {
        assert!(
            (actual - expected).abs() < 2e-10,
            "actual={actual}, expected={expected}"
        );
    }
}

#[test]
fn equal_gram_diagonals_require_both_reconstruction_and_orthogonality() {
    let original = coupled();
    let svd = SVD3::decompose(original, 100, 1e-12).unwrap();
    let sigma = diagonal(
        svd.singular_values.x,
        svd.singular_values.y,
        svd.singular_values.z,
    );
    matrix_close(svd.u * sigma * svd.v.transpose(), original, 2e-10);
    // U=AV/σ 会让单独的重建断言代数抵消，不能用重建替代正交验证。
    assert_orthogonal(svd.u);
    assert_orthogonal(svd.v);
}

#[test]
fn singular_values_are_sorted_for_every_diagonal_permutation() {
    for entries in [
        [1.0, 2.0, 3.0],
        [1.0, 3.0, 2.0],
        [2.0, 1.0, 3.0],
        [2.0, 3.0, 1.0],
        [3.0, 1.0, 2.0],
        [3.0, 2.0, 1.0],
    ] {
        let svd =
            SVD3::decompose(diagonal(entries[0], entries[1], entries[2]), 100, 1e-12).unwrap();
        assert_eq!(svd.singular_values, XYZ::new(3.0, 2.0, 1.0));
    }
}

#[test]
fn condition_number_is_the_largest_to_smallest_singular_ratio() {
    let svd = SVD3::decompose(diagonal(1.0, 3.0, 2.0), 100, 1e-12).unwrap();
    assert!((svd.condition_number() - 3.0).abs() < 2e-10);
}

#[test]
fn full_rank_pseudoinverse_is_a_true_inverse() {
    let original = coupled();
    let svd = SVD3::decompose(original, 100, 1e-12).unwrap();
    let inverse = svd.pseudo_inverse(1e-12);
    matrix_close(original * inverse, Mat3::identity(), 2e-10);
    matrix_close(inverse * original, Mat3::identity(), 2e-10);
}

#[test]
fn rank_deficient_and_zero_svd_still_return_full_orthogonal_bases() {
    for (matrix, rank) in [
        (diagonal(3.0, 2.0, 0.0), 2),
        (diagonal(3.0, 0.0, 0.0), 1),
        (Mat3::zero(), 0),
    ] {
        let svd = SVD3::decompose(matrix, 100, 1e-12).unwrap();
        assert_eq!(svd.rank(1e-10), rank);
        assert_orthogonal(svd.u);
        assert_orthogonal(svd.v);
    }
}

#[test]
fn finite_singular_values_survive_square_overflow_and_underflow_scales() {
    for scale in [1e-200_f64, 1e200] {
        let svd = SVD3::decompose(diagonal(3.0 * scale, 2.0 * scale, scale), 100, 1e-12).unwrap();
        for (actual, expected) in [
            svd.singular_values.x,
            svd.singular_values.y,
            svd.singular_values.z,
        ]
        .into_iter()
        .zip([3.0, 2.0, 1.0])
        {
            assert!(actual.is_finite() && (actual / scale - expected).abs() < 2e-10);
        }
    }
}

#[test]
fn symmetric_rank_two_eigenproblem_has_finite_orthogonal_eigenvectors() {
    let matrix = diagonal(0.0, 2.0, 3.0);
    let eigen = Eigen3::new_symmetric(matrix, 100, 1e-12).sort_descending();
    assert_eq!(eigen.eigenvalues, XYZ::new(3.0, 2.0, 0.0));
    assert_orthogonal(eigen.eigenvectors);
    let lambda = diagonal(
        eigen.eigenvalues.x,
        eigen.eigenvalues.y,
        eigen.eigenvalues.z,
    );
    matrix_close(
        matrix * eigen.eigenvectors,
        eigen.eigenvectors * lambda,
        2e-10,
    );
}

#[test]
fn symmetric_zero_eigenproblem_returns_zero_spectrum_and_a_finite_basis() {
    let eigen = Eigen3::new_symmetric(Mat3::zero(), 100, 1e-12);
    assert_eq!(eigen.eigenvalues, XYZ::new(0.0, 0.0, 0.0));
    assert_orthogonal(eigen.eigenvectors);
}
