use super::support::*;
use rcmg_linalg::{DenseMatrix, DenseSvd, DenseSvdOptions, DenseVector, LinearAlgebraError};

#[test]
fn rectangular_and_rank_deficient_svd_matches_independent_spectrum() {
    for (rows, cols, spectrum) in [
        (7, 3, vec![4.0, 2.0, 0.5]),
        (3, 7, vec![4.0, 2.0, 0.5]),
        (7, 3, vec![4.0, 0.0, 0.0]),
        (3, 7, vec![4.0, 0.0, 0.0]),
        (4, 4, vec![0.0; 4]),
    ] {
        let data = known_matrix(rows, cols, &spectrum, 1.0);
        let a = DenseMatrix::new(rows, cols, data.clone()).unwrap();
        let svd = DenseSvd::decompose(&a, DenseSvdOptions::default()).unwrap();
        assert!(svd.converged(), "{rows}x{cols} {:?}", svd.diagnostics());
        for (i, &actual) in svd.singular_values().iter().enumerate() {
            close(actual, spectrum.get(i).copied().unwrap_or(0.0), 2e-10);
        }
        orthogonal(svd.left_vectors().as_slice(), rows, rows.min(cols), 2e-10);
        orthogonal(svd.right_vectors().as_slice(), cols, cols, 2e-10);
        reconstruction(
            &data,
            svd.left_vectors().as_slice(),
            svd.singular_values(),
            svd.right_vectors().as_slice(),
            (rows, cols),
            1.0,
        );
        assert_eq!(svd.rank(), spectrum.iter().filter(|&&v| v > 0.0).count());
    }
}

#[test]
fn dynamic_svd_preserves_scaled_rotated_spectrum_without_gram_squaring() {
    for scale in [1e-200, 1e200] {
        let data = known_matrix(5, 3, &[3.0, 2.0, 1.0], scale);
        let svd = DenseSvd::decompose(
            &DenseMatrix::new(5, 3, data.clone()).unwrap(),
            DenseSvdOptions::default(),
        )
        .unwrap();
        assert!(svd.converged());
        for (&s, expected) in svd.singular_values().iter().zip([3.0, 2.0, 1.0]) {
            close(s / scale, expected, 2e-10);
        }
        reconstruction(
            &data,
            svd.left_vectors().as_slice(),
            svd.singular_values(),
            svd.right_vectors().as_slice(),
            (5, 3),
            scale,
        );
        orthogonal(svd.left_vectors().as_slice(), 5, 3, 2e-10);
    }
}

#[test]
fn insufficient_budget_retains_candidate_but_refuses_pseudoinverse() {
    let data = known_matrix(5, 4, &[5.0, 3.0, 2.0, 0.2], 1.0);
    let svd = DenseSvd::decompose(
        &DenseMatrix::new(5, 4, data).unwrap(),
        DenseSvdOptions {
            maximum_sweeps: 1,
            relative_tolerance: 1e-12,
        },
    )
    .unwrap();
    assert_eq!(svd.sweeps(), 1);
    assert!(!svd.converged());
    assert!(svd.diagnostics().residual > svd.diagnostics().effective_relative_tolerance);
    assert_eq!(
        svd.solve_pseudoinverse(&DenseVector::new(vec![1.0; 5]).unwrap()),
        Err(LinearAlgebraError::NoConvergence)
    );
}

#[test]
fn checked_svd_revalidates_mutated_inputs_and_options() {
    let mut a = DenseMatrix::new(2, 2, vec![1.0, 0.0, 0.0, 1.0]).unwrap();
    a[(0, 0)] = f64::NAN;
    assert_eq!(
        DenseSvd::decompose(&a, DenseSvdOptions::default()),
        Err(LinearAlgebraError::NonFiniteInput)
    );
    let a = DenseMatrix::new(1, 1, vec![1.0]).unwrap();
    for tolerance in [0.0, -1.0, f64::NAN, 1.0] {
        assert_eq!(
            DenseSvd::decompose(
                &a,
                DenseSvdOptions {
                    relative_tolerance: tolerance,
                    ..Default::default()
                }
            ),
            Err(LinearAlgebraError::InvalidOptions)
        );
    }
    assert_eq!(
        DenseSvd::decompose(
            &a,
            DenseSvdOptions {
                maximum_sweeps: 0,
                ..Default::default()
            }
        ),
        Err(LinearAlgebraError::InvalidOptions)
    );
}

#[test]
fn independent_tiny_singular_direction_is_not_deleted_as_roundoff() {
    let a = DenseMatrix::new(2, 2, vec![1.0, 0.0, 0.0, 1e-200]).unwrap();
    let svd = DenseSvd::decompose(&a, DenseSvdOptions::default()).unwrap();
    assert_eq!(svd.singular_values(), &[1.0, 1e-200]);
    assert_eq!(svd.diagnostics().discarded_column_norm_sum, 0.0);
}

#[test]
fn rank_deficient_least_squares_is_minimum_norm() {
    let a = DenseMatrix::new(2, 3, vec![1.0, 2.0, 3.0, 2.0, 4.0, 6.0]).unwrap();
    let svd = DenseSvd::decompose(&a, DenseSvdOptions::default()).unwrap();
    let x = svd
        .solve_pseudoinverse(&DenseVector::new(vec![1.0, 2.0]).unwrap())
        .unwrap();
    for (&actual, expected) in x
        .as_slice()
        .iter()
        .zip([1.0 / 14.0, 2.0 / 14.0, 3.0 / 14.0])
    {
        close(actual, expected, 2e-10);
    }
    let null = svd.right_null_space();
    for c in 0..null.columns() {
        close((0..3).map(|r| null[(r, c)] * x[r]).sum(), 0.0, 2e-10);
    }
}
