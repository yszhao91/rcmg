//! 质量矩阵与机构约束 Jacobian 的拉格朗日乘子求解。

use alloc::{format, vec, vec::Vec};
use rcmg_linalg::{
    DenseMatrix, SaddlePointOptions, solve_sparse_saddle_point_system,
};

use super::{
    mass,
    model::DynamicIntegrationOptions,
    super::{
        ComponentMotionJacobian, GeneralizedCoordinate, MechanismError, MechanismSystem,
        constraint_manifold,
    },
};

pub(super) fn acceleration(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    jacobians: &[ComponentMotionJacobian],
    generalized_forces: &[f64],
    time: f64,
    tolerance: f64,
    options: DynamicIntegrationOptions,
) -> Result<Vec<f64>, MechanismError> {
    let terms = constraint_manifold::dynamic_terms(
        system, coordinates, time, tolerance, options.constraint_derivative_step,
    )?;
    if terms.residual.is_empty() {
        return mass::solve_response(
            system, jacobians, generalized_forces,
            options.mass_model, options.mass_matrix_regularization,
        );
    }
    let mass = mass::matrix(
        system, jacobians, options.mass_model, options.mass_matrix_regularization,
    )?;
    let frequency = options.constraint_stabilization_frequency;
    let damping = options.constraint_stabilization_damping_ratio;
    let constraint_rhs = (0..terms.jacobian.rows()).map(|index| {
        -terms.curvature[index] - 2.0 * damping * frequency * terms.velocity[index]
            - frequency * frequency * terms.residual[index]
    }).collect::<Vec<_>>();
    solve_kkt(
        &mass, &terms.jacobian, generalized_forces, &constraint_rhs,
        options.constraint_regularization,
    )
}

pub(super) fn velocity_response(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    jacobians: &[ComponentMotionJacobian],
    generalized_impulse: &[f64],
    time: f64,
    tolerance: f64,
    options: DynamicIntegrationOptions,
) -> Result<Vec<f64>, MechanismError> {
    let terms = constraint_manifold::dynamic_terms(
        system, coordinates, time, tolerance, options.constraint_derivative_step,
    )?;
    if terms.residual.is_empty() {
        return mass::solve_response(
            system, jacobians, generalized_impulse,
            options.mass_model, options.mass_matrix_regularization,
        );
    }
    let mass = mass::matrix(
        system, jacobians, options.mass_model, options.mass_matrix_regularization,
    )?;
    solve_kkt(
        &mass, &terms.jacobian, generalized_impulse,
        &vec![0.0; terms.jacobian.rows()], options.constraint_regularization,
    )
}

fn solve_kkt(
    mass: &DenseMatrix,
    jacobian: &DenseMatrix,
    coordinate_rhs: &[f64],
    constraint_rhs: &[f64],
    regularization: f64,
) -> Result<Vec<f64>, MechanismError> {
    let coordinate_count = mass.rows();
    solve_sparse_saddle_point_system(
        mass,
        jacobian,
        coordinate_rhs,
        constraint_rhs,
        SaddlePointOptions {
            primal_regularization: 0.0,
            constraint_regularization: regularization,
            pivot_tolerance: regularization.max(1.0e-14),
        },
    )
        .map(|report| report.solution.as_slice()[..coordinate_count].to_vec())
        .map_err(|error| MechanismError::InvalidDefinition(format!(
            "约束动力 KKT 系统求解失败：{error}"
        )))
}
