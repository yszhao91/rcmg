//! 七域 N1/N2 回归：解析范数、原方程残差与显式终止，不用算法自身作 oracle。
use rcmg_linalg::{
    CsrMatrix, DenseMatrix, DenseVector, IdentityPreconditioner, IterativeSolveOptions,
    IterativeTermination, LinearAlgebraError, SparsePreconditionerMethod, SparseSolveMethod,
    SparseSolveOptions, SparseSystemKind, solve_bicgstab, solve_conjugate_gradient, solve_gmres,
    solve_sparse_system,
};

#[test]
fn representable_norm_does_not_overflow_intermediate_square() {
    for scale in [1.0e200, 1.0e-200, 1.0] {
        let vector = DenseVector::new(vec![3.0 * scale, -4.0 * scale]).unwrap();
        assert!((vector.norm() / scale - 5.0).abs() < 1.0e-14);
    }
    assert_eq!(DenseVector::new(vec![]).unwrap().norm(), 0.0);
    assert_eq!(DenseVector::new(vec![0.0, -0.0]).unwrap().norm(), 0.0);
}

#[test]
fn finite_identity_system_cannot_converge_at_zero_with_large_rhs() {
    let matrix = DenseMatrix::from_rows(&[vec![1.0]]).unwrap();
    let rhs = DenseVector::new(vec![1.0e200]).unwrap();
    let options = IterativeSolveOptions::default();
    let results = [
        solve_conjugate_gradient(&matrix, &rhs, None, &IdentityPreconditioner, options),
        solve_bicgstab(&matrix, &rhs, None, &IdentityPreconditioner, options),
        solve_gmres(&matrix, &rhs, None, &IdentityPreconditioner, 4, options),
    ];
    for result in results {
        match result {
            Ok(report) => {
                assert_eq!(report.termination, IterativeTermination::Converged);
                assert!(report.iterations > 0);
                assert!((report.solution[0] / rhs[0] - 1.0).abs() < 1.0e-8);
                assert!(report.final_residual_norm.is_finite());
            }
            // 当前内积没有全指数缩放；必须明确拒绝，不能伪造收敛。
            Err(LinearAlgebraError::NumericalRange) => {}
            other => panic!("不明确的终止结果: {other:?}"),
        }
    }
}

#[test]
fn nonrepresentable_norm_or_threshold_is_rejected() {
    let matrix = DenseMatrix::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]).unwrap();
    for (values, relative_tolerance) in [(vec![f64::MAX; 2], 1.0e-8), (vec![1.0e200; 2], 1.0e200)] {
        let rhs = DenseVector::new(values).unwrap();
        let options = IterativeSolveOptions {
            relative_tolerance,
            ..Default::default()
        };
        let results = [
            solve_conjugate_gradient(&matrix, &rhs, None, &IdentityPreconditioner, options),
            solve_bicgstab(&matrix, &rhs, None, &IdentityPreconditioner, options),
            solve_gmres(&matrix, &rhs, None, &IdentityPreconditioner, 4, options),
        ];
        for result in results {
            assert_eq!(result.unwrap_err(), LinearAlgebraError::NumericalRange);
        }
    }
}

fn options(method: SparseSolveMethod, maximum_iterations: usize) -> SparseSolveOptions {
    SparseSolveOptions {
        method,
        preconditioner: SparsePreconditionerMethod::Identity,
        gmres_restart_length: 1,
        iterative: IterativeSolveOptions {
            maximum_iterations,
            absolute_tolerance: 1.0e-12,
            relative_tolerance: 1.0e-12,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn sparse_facade_must_not_publish_unconverged_solution_as_success() {
    let matrix = CsrMatrix::new(2, 2, vec![0, 1, 2], vec![0, 1], vec![1.0, 2.0]).unwrap();
    let rhs = DenseVector::new(vec![1.0, 1.0]).unwrap();
    for method in [
        SparseSolveMethod::ConjugateGradient,
        SparseSolveMethod::BiCgStab,
        SparseSolveMethod::Gmres,
    ] {
        assert_eq!(
            solve_sparse_system(
                &matrix,
                &rhs,
                SparseSystemKind::SymmetricPositiveDefinite,
                options(method, 1)
            )
            .unwrap_err(),
            LinearAlgebraError::NoConvergence
        );
        let report = solve_sparse_system(
            &matrix,
            &rhs,
            SparseSystemKind::SymmetricPositiveDefinite,
            options(method, 100),
        )
        .unwrap();
        let actual = (1.0 - report.solution[0]).hypot(1.0 - 2.0 * report.solution[1]);
        assert!(actual <= 3.0e-12, "{method:?}: {actual}");
        assert!((report.residual_norm - actual).abs() < 1.0e-14);
    }
}

#[test]
fn sparse_facade_rejects_breakdown() {
    let matrix = CsrMatrix::new(1, 1, vec![0, 0], vec![], vec![]).unwrap();
    let rhs = DenseVector::new(vec![1.0]).unwrap();
    for method in [
        SparseSolveMethod::ConjugateGradient,
        SparseSolveMethod::BiCgStab,
    ] {
        assert_eq!(
            solve_sparse_system(&matrix, &rhs, SparseSystemKind::General, options(method, 3))
                .unwrap_err(),
            LinearAlgebraError::NoConvergence
        );
    }
}

#[test]
fn zero_recurrence_residual_cannot_publish_infinite_solution() {
    // alpha=1e200、方向=1e150：递推残差为0，但真解1e350不可表示。
    let matrix = DenseMatrix::from_rows(&[vec![1.0e-200]]).unwrap();
    let rhs = DenseVector::new(vec![1.0e150]).unwrap();
    let options = IterativeSolveOptions::default();
    for result in [
        solve_conjugate_gradient(&matrix, &rhs, None, &IdentityPreconditioner, options),
        solve_bicgstab(&matrix, &rhs, None, &IdentityPreconditioner, options),
    ] {
        assert_eq!(result.unwrap_err(), LinearAlgebraError::NumericalRange);
    }
    // GMRES会先遇Arnoldi退化；保留合法未收敛报告，禁止非有限成功。
    if let Ok(report) = solve_gmres(&matrix, &rhs, None, &IdentityPreconditioner, 4, options) {
        assert_ne!(report.termination, IterativeTermination::Converged);
        assert!(report.solution.as_slice().iter().all(|x| x.is_finite()));
    }
}
