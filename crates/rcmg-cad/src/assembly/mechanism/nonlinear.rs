//! 机构闭环到统一非线性最小二乘引擎的适配。

use alloc::{string::{String,ToString},vec::Vec};
use rcmg_calculus::{FiniteDifferenceEvaluationError,FiniteDifferenceOptions,FiniteDifferenceScheme,try_finite_difference_jacobian};
use rcmg_linalg::{DenseMatrix,DenseVector,LinearSolveOptions,solve_least_squares as solve_linear_least_squares};
use rcmg_optim::least_squares::{LeastSquaresConfig,LeastSquaresMethod,try_solve_least_squares};

pub(super) struct NonlinearOutcome{pub values:Vec<f64>,pub iterations:usize,pub converged:bool}

pub(super) fn solve<F,J>(initial:&[f64],tolerance:f64,max_iterations:usize,residual:F,jacobian:J)->Result<NonlinearOutcome,String>
where F:Fn(&[f64])->Result<Vec<f64>,String>,J:Fn(&[f64],&[f64])->Result<Vec<Vec<f64>>,String>{
    let config=LeastSquaresConfig{method:LeastSquaresMethod::Auto,max_iterations,residual_tolerance:tolerance,gradient_tolerance:tolerance,step_tolerance:tolerance,cost_tolerance:tolerance*tolerance,..LeastSquaresConfig::default()};
    let result=try_solve_least_squares(initial,&config,|values|residual(values),|values|{let base=residual(values)?;jacobian(values,&base)})?;
    let converged=result.converged();
    Ok(NonlinearOutcome{values:result.parameters,iterations:result.iterations,converged})
}

pub(super) fn jacobian<F>(values:&[f64],base:&[f64],residual:&F)->Result<Vec<Vec<f64>>,String>
where F:Fn(&[f64])->Result<Vec<f64>,String>{
    let options=FiniteDifferenceOptions{absolute_step:f64::EPSILON.sqrt(),relative_step:f64::EPSILON.sqrt(),scheme:FiniteDifferenceScheme::Forward};
    let report=try_finite_difference_jacobian(values,residual,options).map_err(|error|match error{FiniteDifferenceEvaluationError::Evaluation(error)=>error,FiniteDifferenceEvaluationError::FiniteDifference(error)=>error.to_string()})?;
    if report.values.len()!=base.len(){return Err("机构残差维数在数值微分期间发生变化".into());}Ok(report.jacobian.to_rows())
}

pub(super) fn least_squares(matrix:&[Vec<f64>],right_hand_side:&[f64])->Option<Vec<f64>>{
    let matrix=DenseMatrix::from_rows(matrix).ok()?;let right_hand_side=DenseVector::new(right_hand_side.to_vec()).ok()?;
    solve_linear_least_squares(&matrix,&right_hand_side,LinearSolveOptions::default()).ok().map(|report|report.solution.into_values())
}
