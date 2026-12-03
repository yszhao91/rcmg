//! 最小二乘步长策略。

extern crate alloc;

use alloc::vec::Vec;

use super::linear::{dot, norm};
use super::normal::{NormalEquationMatrix, NormalEquationWorkspace};

pub(crate) fn gauss_newton(
    normal: &NormalEquationMatrix,
    gradient: &[f64],
    regularization: f64,
    workspace: &mut NormalEquationWorkspace,
) -> Option<Vec<f64>> {
    let shift = alloc::vec![regularization.max(0.0); normal.dimension()];
    let rhs = gradient.iter().map(|value| -*value).collect::<Vec<_>>();
    normal.solve_shifted(&rhs, &shift, workspace)
}

pub(crate) fn levenberg_marquardt(
    normal: &NormalEquationMatrix,
    gradient: &[f64],
    damping: f64,
    regularization: f64,
    workspace: &mut NormalEquationWorkspace,
) -> Option<Vec<f64>> {
    let shift = (0..normal.dimension())
        .map(|index| {
            regularization.max(0.0) + damping.max(0.0) * normal.diagonal(index).abs().max(1.0)
        })
        .collect::<Vec<_>>();
    let rhs = gradient.iter().map(|value| -*value).collect::<Vec<_>>();
    normal.solve_shifted(&rhs, &shift, workspace)
}

pub(crate) fn gradient_step(gradient: &[f64]) -> Vec<f64> {
    gradient.iter().map(|value| -*value).collect()
}

pub(crate) fn dog_leg(
    jacobian_times_gradient: &[f64],
    normal: &NormalEquationMatrix,
    gradient: &[f64],
    radius: f64,
    regularization: f64,
    workspace: &mut NormalEquationWorkspace,
) -> Option<Vec<f64>> {
    let gauss_newton = gauss_newton(normal, gradient, regularization, workspace)?;
    if norm(&gauss_newton) <= radius {
        return Some(gauss_newton);
    }

    let denominator = dot(jacobian_times_gradient, jacobian_times_gradient);
    if denominator <= f64::EPSILON {
        return Some(scale_to_radius(gradient_step(gradient), radius));
    }
    let alpha = dot(gradient, gradient) / denominator;
    let cauchy = gradient
        .iter()
        .map(|value| -alpha * value)
        .collect::<Vec<_>>();
    if norm(&cauchy) >= radius {
        return Some(scale_to_radius(cauchy, radius));
    }

    let difference = gauss_newton
        .iter()
        .zip(&cauchy)
        .map(|(full, steepest)| full - steepest)
        .collect::<Vec<_>>();
    let a = dot(&difference, &difference);
    let b = 2.0 * dot(&cauchy, &difference);
    let c = dot(&cauchy, &cauchy) - radius * radius;
    let discriminant = (b * b - 4.0 * a * c).max(0.0);
    let beta = (-b + discriminant.sqrt()) / (2.0 * a.max(f64::EPSILON));
    Some(
        cauchy
            .iter()
            .zip(difference)
            .map(|(steepest, delta)| steepest + beta.clamp(0.0, 1.0) * delta)
            .collect(),
    )
}

pub(crate) fn predicted_reduction(
    gradient: &[f64],
    normal: &NormalEquationMatrix,
    step: &[f64],
) -> f64 {
    let quadratic = normal
        .multiply(step)
        .unwrap_or_else(|| alloc::vec![f64::NAN; step.len()]);
    (-dot(gradient, step) - 0.5 * dot(step, &quadratic)).max(f64::EPSILON)
}

fn scale_to_radius(mut values: Vec<f64>, radius: f64) -> Vec<f64> {
    let length = norm(&values);
    if length > 0.0 {
        for value in &mut values {
            *value *= radius / length;
        }
    }
    values
}
