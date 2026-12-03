//! 数值适配失败负控，不能返回看似成功的全零SVD或行置换。
use super::*;

#[test]
fn svd_rejects_unconverged_budget_instead_of_publishing_candidate() {
    let matrix = DenseMatrix::new(
        3,
        3,
        alloc::vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0],
    )
    .unwrap();
    assert!(matches!(
        compute_svd(&matrix, 1e-6, 1),
        Err(LinearAlgebraError::NoConvergence)
    ));
    let result = compute_svd(&matrix, 1e-6, 100).unwrap();
    assert_eq!(result.rank(1e-6), 3);
}

#[test]
fn qr_partition_propagates_bad_data_and_shape_instead_of_zero_rank() {
    let mut matrix = DenseMatrix::new(2, 2, alloc::vec![1.0, 0.0, 0.0, 1.0]).unwrap();
    matrix[(0, 0)] = f64::NAN;
    assert_eq!(
        qr_rank_with_row_pivoting(&matrix, 1e-6),
        Err(LinearAlgebraError::NonFiniteInput)
    );
    assert_eq!(
        partition_constraint_rows(&matrix, 1, 1e-6),
        Err(LinearAlgebraError::NonFiniteInput)
    );
    let empty = DenseMatrix::zeros(0, 2);
    assert_eq!(
        qr_rank_with_row_pivoting(&empty, 1e-6),
        Err(LinearAlgebraError::DimensionMismatch)
    );
}

#[test]
fn svd_compatibility_spectrum_rejects_f32_overflow_or_underflow() {
    for scale in [1e40, 1e-50] {
        let matrix = DenseMatrix::new(1, 1, alloc::vec![scale]).unwrap();
        assert!(matches!(
            compute_svd(&matrix, 1e-6, 64),
            Err(LinearAlgebraError::NumericalRange)
        ));
    }
}
