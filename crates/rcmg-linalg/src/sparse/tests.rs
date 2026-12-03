use super::*;
use crate::{DenseMatrix, DenseVector, SaddlePointOptions};

fn symmetric_system(diagonal: [f64; 3]) -> CsrMatrix {
    let mut matrix = CooMatrix::new(3, 3);
    for (index, value) in diagonal.into_iter().enumerate() {
        matrix.push(index, index, value).unwrap();
    }
    matrix.push(0, 1, -1.0).unwrap();
    matrix.push(1, 0, -1.0).unwrap();
    matrix.push(1, 2, -1.0).unwrap();
    matrix.push(2, 1, -1.0).unwrap();
    matrix.to_csr(0.0).unwrap()
}

#[test]
fn symbolic_analysis_can_be_reused_for_new_values() {
    let first = symmetric_system([4.0, 4.0, 4.0]);
    let second = symmetric_system([5.0, 6.0, 7.0]);
    let symbolic = analyze_sparse_symmetric_pattern(&first, SparseOrdering::MinimumDegree).unwrap();
    assert!(symbolic.matches_pattern(&second));
    let factor =
        SparseLdlt::decompose_with_symbolic(&second, &symbolic, SparseLdltOptions::default())
            .unwrap();
    let solution = factor
        .solve(&DenseVector::new(vec![4.0, 10.0, 12.0]).unwrap())
        .unwrap();
    assert_eq!(solution.len(), 3);
}

#[test]
fn symbolic_analysis_rejects_changed_pattern() {
    let matrix = symmetric_system([4.0, 4.0, 4.0]);
    let symbolic = analyze_sparse_symmetric_pattern(&matrix, SparseOrdering::Natural).unwrap();
    let mut changed = CooMatrix::new(3, 3);
    for index in 0..3 {
        changed.push(index, index, 4.0).unwrap();
    }
    assert!(!symbolic.matches_pattern(&changed.to_csr(0.0).unwrap()));
}

#[test]
fn sparse_saddle_point_uses_unified_solver() {
    let primal = DenseMatrix::new(2, 2, vec![2.0, 0.0, 0.0, 2.0]).unwrap();
    let constraints = DenseMatrix::new(1, 2, vec![1.0, 1.0]).unwrap();
    let report = solve_sparse_saddle_point_system(
        &primal,
        &constraints,
        &[0.0, 0.0],
        &[1.0],
        SaddlePointOptions {
            primal_regularization: 0.0,
            constraint_regularization: 1.0e-12,
            pivot_tolerance: 1.0e-14,
        },
    )
    .unwrap();
    assert_eq!(report.solution.len(), 3);
    assert!(report.residual_norm < 1.0e-8);
}
