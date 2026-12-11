//! 机构位置约束、Jacobian 和沿运动轨迹导数的唯一装配入口。

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use rcmg_calculus::{
    AutoDiffEvaluationError, Dual64, SecondOrderDual64, try_directional_derivatives,
    try_evaluate_value_and_jacobian, try_evaluate_value_jacobian_hessians,
};
use rcmg_linalg::DenseMatrix;

use super::{
    GeneralizedCoordinate, MechanismError, MechanismSystem, evaluate_motion_law, kinematics,
    scalar_equations,
};

pub(super) struct DynamicConstraintTerms {
    pub residual: Vec<f64>,
    pub jacobian: DenseMatrix,
    pub velocity: Vec<f64>,
    pub curvature: Vec<f64>,
}

pub(super) struct ConstraintLinearization {
    pub residual: Vec<f64>,
    pub jacobian: DenseMatrix,
}

/// 速度和加速度约束所需的精确一阶与二阶位置导数。
pub(super) struct DifferentialConstraintTerms {
    pub jacobian: Vec<Vec<f64>>,
    pub curvature: Vec<f64>,
}

/// 为诊断装配完整位置系统，包含传动、接触、闭环和活动驱动。
pub(super) fn report_linearization(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    time: f64,
    tolerance: f64,
) -> Result<ConstraintLinearization, MechanismError> {
    let indices = indices(coordinates)?;
    let positions = coordinates
        .iter()
        .map(|value| value.position)
        .collect::<Vec<_>>();
    let automatic = try_evaluate_value_and_jacobian(&positions, |variables: &[Dual64]| {
        let mut result = scalar_equations::residuals(system, variables, &indices)
            .map_err(|error| error.to_string())?;
        result.extend(kinematics::closure_residuals(
            &system.component_poses,
            &system.joints,
            variables,
            &indices,
            tolerance,
        )?);
        append_driver_residuals(system, variables, &indices, Some(time), &mut result)
            .map_err(|error| error.to_string())?;
        Ok(result)
    })
    .map_err(|error| MechanismError::InvalidDefinition(map_ad_error(error)))?;
    let jacobian = automatic
        .jacobian
        .to_dense()
        .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    Ok(ConstraintLinearization {
        residual: automatic.values.into_values(),
        jacobian,
    })
}

pub(super) fn position_residuals(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    tolerance: f64,
) -> Result<Vec<f64>, MechanismError> {
    let indices = indices(coordinates)?;
    let positions = coordinates
        .iter()
        .map(|value| value.position)
        .collect::<Vec<_>>();
    raw_residuals(system, coordinates, &positions, &indices, tolerance, None)
}

pub(super) fn reduced_jacobian(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    tolerance: f64,
    unknown: &[usize],
    candidate: &[f64],
) -> Result<Vec<Vec<f64>>, String> {
    let indices = indices(coordinates).map_err(|error| error.to_string())?;
    let automatic = try_evaluate_value_and_jacobian(candidate, |variables: &[Dual64]| {
        let mut positions = coordinates
            .iter()
            .map(|value| Dual64::constant(value.position))
            .collect::<Vec<_>>();
        for (coordinate, value) in unknown.iter().zip(variables) {
            positions[*coordinate] = value.clone();
        }
        raw_scalar_residuals(system, &positions, &indices, tolerance, None)
            .map_err(|error| error.to_string())
    })
    .map_err(map_ad_error)?;
    automatic
        .jacobian
        .to_dense()
        .map_err(|error| error.to_string())
        .map(|matrix| matrix.to_rows())
}

/// 使用二阶自动微分计算 `J` 和每个约束的 `vᵀHv`，避免二阶有限差分消减误差。
pub(super) fn differential_terms(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    tolerance: f64,
    velocities: &[f64],
) -> Result<DifferentialConstraintTerms, MechanismError> {
    if coordinates.len() != velocities.len() {
        return Err(MechanismError::InvalidDefinition(
            "机构微分状态维数不一致".to_string(),
        ));
    }
    let indices = indices(coordinates)?;
    let positions = coordinates
        .iter()
        .map(|coordinate| coordinate.position)
        .collect::<Vec<_>>();
    let automatic =
        try_evaluate_value_jacobian_hessians(&positions, |variables: &[SecondOrderDual64]| {
            raw_scalar_residuals(system, variables, &indices, tolerance, None)
                .map_err(|error| error.to_string())
        })
        .map_err(|error| MechanismError::InvalidDefinition(map_ad_error(error)))?;
    let jacobian = automatic
        .jacobian
        .to_dense()
        .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?
        .to_rows();
    let curvature = automatic
        .hessians
        .iter()
        .map(|hessian| {
            let mut value = 0.0;
            for row in 0..hessian.rows() {
                for entry in hessian.row_offsets()[row]..hessian.row_offsets()[row + 1] {
                    value += velocities[row]
                        * hessian.values()[entry]
                        * velocities[hessian.column_indices()[entry]];
                }
            }
            value
        })
        .collect();
    Ok(DifferentialConstraintTerms {
        jacobian,
        curvature,
    })
}

pub(super) fn dynamic_terms(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    time: f64,
    tolerance: f64,
    derivative_step: f64,
) -> Result<DynamicConstraintTerms, MechanismError> {
    let indices = indices(coordinates)?;
    let positions = coordinates
        .iter()
        .map(|value| value.position)
        .collect::<Vec<_>>();
    let velocities = coordinates
        .iter()
        .map(|value| value.velocity)
        .collect::<Vec<_>>();
    let automatic = try_evaluate_value_and_jacobian(&positions, |variables: &[Dual64]| {
        raw_scalar_residuals(system, variables, &indices, tolerance, Some(time))
            .map_err(|error| error.to_string())
    })
    .map_err(|error| MechanismError::InvalidDefinition(map_ad_error(error)))?;
    let dense = automatic
        .jacobian
        .to_dense()
        .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    let active = (0..dense.rows())
        .filter(|row| {
            automatic.values[*row].abs() > tolerance
                || (0..dense.columns()).any(|column| dense[(*row, column)].abs() > tolerance)
        })
        .collect::<Vec<_>>();
    let directional = try_directional_derivatives(
        time,
        &positions,
        &velocities,
        derivative_step,
        |sample_time, sample_positions| {
            raw_residuals(
                system,
                coordinates,
                sample_positions,
                &indices,
                tolerance,
                Some(sample_time),
            )
            .map_err(|error| error.to_string())
        },
    )
    .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    let rows = active
        .iter()
        .map(|row| {
            (0..dense.columns())
                .map(|column| dense[(*row, column)])
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    Ok(DynamicConstraintTerms {
        residual: active.iter().map(|row| directional.value[*row]).collect(),
        jacobian: DenseMatrix::from_rows(&rows)
            .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?,
        velocity: active.iter().map(|row| directional.first[*row]).collect(),
        curvature: active.iter().map(|row| directional.second[*row]).collect(),
    })
}

fn raw_residuals(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    positions: &[f64],
    indices: &BTreeMap<String, usize>,
    tolerance: f64,
    time: Option<f64>,
) -> Result<Vec<f64>, MechanismError> {
    let mut sample = coordinates.to_vec();
    for (coordinate, position) in sample.iter_mut().zip(positions) {
        coordinate.position = *position;
    }
    let mut result = if time.is_some() {
        scalar_equations::bilateral_residuals(system, positions, indices)?
    } else {
        scalar_equations::residuals(system, positions, indices)?
    };
    let solved = kinematics::solve(&system.component_poses, &system.joints, &sample, tolerance)
        .map_err(MechanismError::InvalidDefinition)?;
    for (_, closure) in solved.closures {
        result.extend(closure);
    }
    append_driver_residuals(system, positions, indices, time, &mut result)?;
    Ok(result)
}

fn raw_scalar_residuals<S: rcmg_traits::DifferentiableScalar>(
    system: &MechanismSystem,
    positions: &[S],
    indices: &BTreeMap<String, usize>,
    tolerance: f64,
    time: Option<f64>,
) -> Result<Vec<S>, MechanismError> {
    let mut result = if time.is_some() {
        scalar_equations::bilateral_residuals(system, positions, indices)?
    } else {
        scalar_equations::residuals(system, positions, indices)?
    };
    result.extend(
        kinematics::closure_residuals(
            &system.component_poses,
            &system.joints,
            positions,
            indices,
            tolerance,
        )
        .map_err(MechanismError::InvalidDefinition)?,
    );
    append_driver_residuals(system, positions, indices, time, &mut result)?;
    Ok(result)
}

fn append_driver_residuals<S: rcmg_traits::DifferentiableScalar>(
    system: &MechanismSystem,
    positions: &[S],
    indices: &BTreeMap<String, usize>,
    time: Option<f64>,
    result: &mut Vec<S>,
) -> Result<(), MechanismError> {
    let Some(time) = time else {
        return Ok(());
    };
    for driver in system.drivers.iter().filter(|driver| driver.enabled) {
        let target = evaluate_motion_law(&driver.law, time).map_err(|message| {
            MechanismError::InvalidDefinition(alloc::format!("驱动 {}：{message}", driver.id))
        })?;
        let index = indices
            .get(&driver.coordinate_id)
            .copied()
            .ok_or_else(|| MechanismError::MissingCoordinate(driver.coordinate_id.clone()))?;
        result.push(positions[index].clone() - S::constant(target.position));
    }
    Ok(())
}

fn indices(
    coordinates: &[GeneralizedCoordinate],
) -> Result<BTreeMap<String, usize>, MechanismError> {
    let mut result = BTreeMap::new();
    for (index, coordinate) in coordinates.iter().enumerate() {
        if result.insert(coordinate.id.clone(), index).is_some() {
            return Err(MechanismError::DuplicateId(coordinate.id.clone()));
        }
    }
    Ok(result)
}

fn map_ad_error(error: AutoDiffEvaluationError<String>) -> String {
    match error {
        AutoDiffEvaluationError::Evaluation(error) => error,
        AutoDiffEvaluationError::AutoDiff(error) => error.to_string(),
    }
}
