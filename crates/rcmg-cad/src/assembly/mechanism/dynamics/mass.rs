//! 组件空间质量属性到广义质量矩阵的统一装配。

use alloc::{collections::BTreeMap, format, string::ToString, vec, vec::Vec};

use rcmg_linalg::{
    DenseMatrix, DenseVector, LinearSolveOptions, solve_linear_system,
};

use super::{
    super::{ComponentMassProperties, ComponentMotionJacobian, MechanismError, MechanismSystem},
    model::DynamicMassModel,
};
use super::super::spatial_math::{add, cross, dot, rotate, rotate_tensor, tensor_vector};

pub(super) fn validate_system(system: &MechanismSystem) -> Result<(), MechanismError> {
    let mut identifiers = BTreeMap::new();
    for value in &system.component_mass_properties {
        validate(value)?;
        if identifiers.insert(value.component_id.as_str(), ()).is_some() {
            return Err(MechanismError::InvalidDefinition(format!(
                "组件 {} 存在重复质量属性", value.component_id
            )));
        }
    }
    Ok(())
}

pub(super) fn solve_response(
    system: &MechanismSystem,
    jacobians: &[ComponentMotionJacobian],
    right_hand_side: &[f64],
    model: DynamicMassModel,
    regularization: f64,
) -> Result<Vec<f64>, MechanismError> {
    let matrix = matrix(system, jacobians, model, regularization)?;
    let right_hand_side = DenseVector::new(right_hand_side.to_vec())
        .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    solve_linear_system(&matrix, &right_hand_side, LinearSolveOptions::default())
        .map(|report| report.solution.into_values())
        .map_err(|error| MechanismError::InvalidDefinition(format!(
            "广义质量矩阵求解失败：{error}"
        )))
}

pub(super) fn kinetic_energy(
    system: &MechanismSystem,
    jacobians: &[ComponentMotionJacobian],
    model: DynamicMassModel,
) -> Result<f64, MechanismError> {
    let matrix = matrix(system, jacobians, model, 0.0)?;
    let velocity = DenseVector::new(
        system.coordinates.iter().map(|coordinate| coordinate.velocity).collect(),
    ).map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    let momentum = matrix.multiply_vector(&velocity)
        .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    Ok(0.5 * velocity.as_slice().iter().zip(momentum.as_slice())
        .map(|(velocity, momentum)| velocity * momentum).sum::<f64>())
}

pub(super) fn matrix(
    system: &MechanismSystem,
    jacobians: &[ComponentMotionJacobian],
    model: DynamicMassModel,
    regularization: f64,
) -> Result<DenseMatrix, MechanismError> {
    let dimension = system.coordinates.len();
    let mut values = vec![0.0; dimension * dimension];
    if matches!(model, DynamicMassModel::GeneralizedDiagonal | DynamicMassModel::Hybrid) {
        for (index, coordinate) in system.coordinates.iter().enumerate() {
            if !coordinate.effective_mass.is_finite() || coordinate.effective_mass <= 0.0 {
                return Err(MechanismError::InvalidDefinition(format!(
                    "坐标 {} 的等效质量或转动惯量必须为正有限数", coordinate.id
                )));
            }
            values[index * dimension + index] += coordinate.effective_mass;
        }
    }
    if matches!(model, DynamicMassModel::RigidComponents | DynamicMassModel::Hybrid) {
        assemble_rigid_components(system, jacobians, &mut values, dimension)?;
    }
    for index in 0..dimension { values[index * dimension + index] += regularization; }
    DenseMatrix::new(dimension, dimension, values)
        .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))
}

fn assemble_rigid_components(
    system: &MechanismSystem,
    jacobians: &[ComponentMotionJacobian],
    result: &mut [f64],
    dimension: usize,
) -> Result<(), MechanismError> {
    let mut properties = BTreeMap::new();
    for value in &system.component_mass_properties {
        validate(value)?;
        if properties.insert(value.component_id.as_str(), value).is_some() {
            return Err(MechanismError::InvalidDefinition(format!(
                "组件 {} 存在重复质量属性", value.component_id
            )));
        }
    }
    for jacobian in jacobians {
        let moving = jacobian.linear.iter().chain(&jacobian.angular)
            .flatten().any(|value| value.abs() > 1.0e-14);
        let Some(properties) = properties.get(jacobian.component_id.as_str()) else {
            if moving {
                return Err(MechanismError::InvalidDefinition(format!(
                    "运动组件 {} 缺少刚体质量属性", jacobian.component_id
                )));
            }
            continue;
        };
        let arm = rotate(jacobian.pose.rotation, properties.center_of_mass);
        let inertia = rotate_tensor(
            properties.inertia_about_center_of_mass, jacobian.pose.rotation,
        );
        for first in 0..dimension {
            let first_angular = column(&jacobian.angular, first);
            let first_linear = add(column(&jacobian.linear, first), cross(first_angular, arm));
            for second in first..dimension {
                let second_angular = column(&jacobian.angular, second);
                let second_linear = add(column(&jacobian.linear, second), cross(second_angular, arm));
                let value = properties.mass * dot(first_linear, second_linear)
                    + dot(first_angular, tensor_vector(inertia, second_angular));
                result[first * dimension + second] += value;
                if first != second { result[second * dimension + first] += value; }
            }
        }
    }
    Ok(())
}

fn validate(value: &ComponentMassProperties) -> Result<(), MechanismError> {
    let inertia = value.inertia_about_center_of_mass;
    let finite = value.mass.is_finite() && value.mass > 0.0
        && value.center_of_mass.iter().chain(&inertia).all(|number| number.is_finite());
    let scale = inertia.iter().map(|number| number.abs()).fold(1.0_f64, f64::max);
    let tolerance = 1.0e-12 * scale;
    let symmetric = (inertia[1] - inertia[3]).abs() <= tolerance
        && (inertia[2] - inertia[6]).abs() <= tolerance
        && (inertia[5] - inertia[7]).abs() <= tolerance;
    let second_xy = inertia[0] * inertia[4] - inertia[1] * inertia[1];
    let second_xz = inertia[0] * inertia[8] - inertia[2] * inertia[2];
    let second_yz = inertia[4] * inertia[8] - inertia[5] * inertia[5];
    let determinant = inertia[0] * (inertia[4] * inertia[8] - inertia[5] * inertia[7])
        - inertia[1] * (inertia[3] * inertia[8] - inertia[5] * inertia[6])
        + inertia[2] * (inertia[3] * inertia[7] - inertia[4] * inertia[6]);
    let semidefinite = inertia[0] >= -tolerance && inertia[4] >= -tolerance
        && inertia[8] >= -tolerance && second_xy >= -tolerance
        && second_xz >= -tolerance && second_yz >= -tolerance
        && determinant >= -tolerance;
    if !finite || !symmetric || !semidefinite {
        return Err(MechanismError::InvalidDefinition(format!(
            "组件 {} 的质量、质心或惯量张量无效", value.component_id
        )));
    }
    Ok(())
}

fn column(matrix: &[Vec<f64>; 3], index: usize) -> [f64; 3] {
    core::array::from_fn(|row| matrix[row][index])
}
