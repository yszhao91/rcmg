use super::*;

fn rosenbrock_residual(x: &[f64]) -> Vec<f64> {
    vec![10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0]]
}

fn rosenbrock_jacobian(x: &[f64]) -> Vec<Vec<f64>> {
    vec![vec![-20.0 * x[0], 10.0], vec![-1.0, 0.0]]
}

#[test]
fn dog_leg_solves_nonlinear_problem() {
    let config = LeastSquaresConfig {
        method: LeastSquaresMethod::DogLeg,
        max_step: 4.0,
        ..LeastSquaresConfig::default()
    };
    let result = solve_least_squares(
        &[-1.2, 1.0],
        &config,
        rosenbrock_residual,
        rosenbrock_jacobian,
    );
    assert!(result.converged());
    assert!((result.parameters[0] - 1.0).abs() < 1.0e-5);
    assert!((result.parameters[1] - 1.0).abs() < 1.0e-5);
}

#[test]
fn all_methods_solve_linear_problem() {
    for method in [
        LeastSquaresMethod::Newton,
        LeastSquaresMethod::GaussNewton,
        LeastSquaresMethod::LevenbergMarquardt,
        LeastSquaresMethod::DogLeg,
        LeastSquaresMethod::GradientDescent,
    ] {
        let config = LeastSquaresConfig {
            method,
            max_iterations: 300,
            max_step: 8.0,
            ..LeastSquaresConfig::default()
        };
        let result = solve_least_squares(
            &[0.0, 0.0],
            &config,
            |x| vec![x[0] + x[1] - 3.0, 2.0 * x[0] - x[1]],
            |_| vec![vec![1.0, 1.0], vec![2.0, -1.0]],
        );
        assert!(result.converged(), "method={method:?}, result={result:?}");
    }
}
