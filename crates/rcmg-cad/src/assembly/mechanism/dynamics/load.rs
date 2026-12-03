use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use super::super::spatial_math::{add, rotate, scale};
use super::super::{
    ComponentMotionJacobian, DynamicLoad, EffortLimits, GeneralizedCoordinate, MechanismError,
    MechanismSystem, ServoGains, SpatialWrench, evaluate_generalized_servo, kinematics,
    project_spatial_wrench,
};
use super::{actuator, contact, mass, model::DynamicIntegrationOptions};

pub(super) fn coordinate_indices(system: &MechanismSystem) -> BTreeMap<String, usize> {
    system
        .coordinates
        .iter()
        .enumerate()
        .map(|(index, value)| (value.id.clone(), index))
        .collect()
}

pub(super) fn continuous_derivative(
    system: &MechanismSystem,
    indices: &BTreeMap<String, usize>,
    state: &[f64],
    time: f64,
    tolerance: f64,
    options: DynamicIntegrationOptions,
    telemetry: &mut contact::ContactTelemetry,
) -> Result<Vec<f64>, MechanismError> {
    let dimension = system.coordinates.len();
    if state.len() != dimension * 2 {
        return Err(MechanismError::InvalidDefinition(
            "机构动力状态维数发生变化".to_string(),
        ));
    }
    let coordinates = coordinates_at_state(system, state);
    let jacobians = kinematics::motion_jacobians(
        &system.component_poses,
        &system.joints,
        &coordinates,
        tolerance,
    )
    .map_err(MechanismError::InvalidDefinition)?;
    let mut generalized_forces = vec![0.0; dimension];
    for load in &system.loads {
        match load {
            DynamicLoad::GeneralizedForce {
                coordinate_id,
                value,
                ..
            } => {
                generalized_forces[index_of(indices, coordinate_id)?] += value;
            }
            DynamicLoad::GeneralizedEffort {
                id,
                coordinate_id,
                law,
                minimum,
                maximum,
            } => {
                let value = actuator::bounded_effort(id, law, *minimum, *maximum, time)?;
                generalized_forces[index_of(indices, coordinate_id)?] += value;
            }
            DynamicLoad::GeneralizedServo {
                id,
                coordinate_id,
                target,
                proportional_gain,
                derivative_gain,
                acceleration_feedforward_gain,
                minimum,
                maximum,
            } => {
                let index = index_of(indices, coordinate_id)?;
                let evaluation = evaluate_generalized_servo(
                    target,
                    time,
                    state[index],
                    state[dimension + index],
                    ServoGains {
                        proportional: *proportional_gain,
                        derivative: *derivative_gain,
                        acceleration_feedforward: *acceleration_feedforward_gain,
                    },
                    EffortLimits {
                        minimum: *minimum,
                        maximum: *maximum,
                    },
                )
                .map_err(|error| {
                    MechanismError::InvalidDefinition(format!("伺服执行器 {id}: {error}"))
                })?;
                generalized_forces[index] += evaluation.applied_effort;
            }
            DynamicLoad::SpringDamper {
                coordinate_id,
                rest,
                stiffness,
                damping,
                ..
            } => {
                let index = index_of(indices, coordinate_id)?;
                generalized_forces[index] +=
                    -stiffness * (state[index] - rest) - damping * state[dimension + index];
            }
            DynamicLoad::BodyForce {
                component_id,
                force,
                point,
                ..
            } => {
                let jacobian = component_jacobian(&jacobians, component_id)?;
                accumulate_wrench(
                    &mut generalized_forces,
                    jacobian,
                    SpatialWrench {
                        force: *force,
                        torque: [0.0; 3],
                        application_point: *point,
                    },
                )?;
            }
            DynamicLoad::BodyTorque {
                component_id,
                torque,
                ..
            } => {
                let jacobian = component_jacobian(&jacobians, component_id)?;
                accumulate_wrench(
                    &mut generalized_forces,
                    jacobian,
                    SpatialWrench {
                        force: [0.0; 3],
                        torque: *torque,
                        application_point: jacobian.pose.translation,
                    },
                )?;
            }
            DynamicLoad::BodyWrench {
                id,
                component_id,
                force,
                torque,
                point,
                amplitude,
            } => {
                let jacobian = component_jacobian(&jacobians, component_id)?;
                let amplitude = actuator::signal(id, amplitude, time)?;
                accumulate_wrench(
                    &mut generalized_forces,
                    jacobian,
                    SpatialWrench {
                        force: scale(*force, amplitude),
                        torque: scale(*torque, amplitude),
                        application_point: *point,
                    },
                )?;
            }
            DynamicLoad::Gravity { acceleration, .. } => {
                for mass in &system.component_mass_properties {
                    let jacobian = component_jacobian(&jacobians, &mass.component_id)?;
                    let center = add(
                        jacobian.pose.translation,
                        rotate(jacobian.pose.rotation, mass.center_of_mass),
                    );
                    let force = scale(*acceleration, mass.mass);
                    accumulate_wrench(
                        &mut generalized_forces,
                        jacobian,
                        SpatialWrench {
                            force,
                            torque: [0.0; 3],
                            application_point: center,
                        },
                    )?;
                }
            }
            _ => {}
        }
    }
    let mut derivative = vec![0.0; dimension * 2];
    let accelerations = contact::acceleration(
        contact::ContactAccelerationRequest {
            system,
            coordinates: &coordinates,
            jacobians: &jacobians,
            generalized_forces: &generalized_forces,
            time,
            tolerance,
            options,
        },
        telemetry,
    )?;
    for (index, _) in system.coordinates.iter().enumerate() {
        derivative[index] = state[dimension + index];
        derivative[dimension + index] = accelerations[index];
    }
    Ok(derivative)
}

pub(super) fn integration_boundaries(
    system: &MechanismSystem,
    start: f64,
    end: f64,
) -> Result<Vec<f64>, MechanismError> {
    super::super::mechanism_integration_boundaries(system, start, end).map_err(|error| {
        MechanismError::InvalidDefinition(format!("机构积分事件计划失败: {error}"))
    })
}
pub(super) fn apply_generalized_impulses(
    system: &mut MechanismSystem,
    indices: &BTreeMap<String, usize>,
    time: f64,
    tolerance: f64,
    options: DynamicIntegrationOptions,
) -> Result<(), MechanismError> {
    let jacobians = kinematics::motion_jacobians(
        &system.component_poses,
        &system.joints,
        &system.coordinates,
        tolerance,
    )
    .map_err(MechanismError::InvalidDefinition)?;
    let mut impulses = vec![0.0; system.coordinates.len()];
    for load in &system.loads {
        match load {
            DynamicLoad::GeneralizedImpulse {
                coordinate_id,
                impulse,
                event_time,
                ..
            } if nearly_equal(*event_time, time) => {
                let index = index_of(indices, coordinate_id)?;
                impulses[index] += impulse;
            }
            DynamicLoad::Impulse {
                component_id,
                impulse,
                point,
                event_time,
                ..
            } if nearly_equal(*event_time, time) => {
                let jacobian = component_jacobian(&jacobians, component_id)?;
                accumulate_wrench(
                    &mut impulses,
                    jacobian,
                    SpatialWrench {
                        force: *impulse,
                        torque: [0.0; 3],
                        application_point: *point,
                    },
                )?;
            }
            DynamicLoad::AngularImpulse {
                component_id,
                impulse,
                event_time,
                ..
            } if nearly_equal(*event_time, time) => {
                let jacobian = component_jacobian(&jacobians, component_id)?;
                accumulate_wrench(
                    &mut impulses,
                    jacobian,
                    SpatialWrench {
                        force: [0.0; 3],
                        torque: *impulse,
                        application_point: jacobian.pose.translation,
                    },
                )?;
            }
            _ => {}
        }
    }
    let velocity_change = mass::solve_response(
        system,
        &jacobians,
        &impulses,
        options.mass_model,
        options.mass_matrix_regularization,
    )?;
    for (coordinate, change) in system.coordinates.iter_mut().zip(velocity_change) {
        coordinate.velocity += change;
    }
    Ok(())
}

pub(super) fn unsupported_load_diagnostics(system: &MechanismSystem) -> Vec<String> {
    if system
        .loads
        .iter()
        .any(|load| matches!(load, DynamicLoad::Gravity { .. }))
        && system.component_mass_properties.is_empty()
    {
        vec!["存在重力载荷，但没有组件质量属性；重力不会产生广义力".to_string()]
    } else {
        Vec::new()
    }
}

pub(super) fn state_from_system(system: &MechanismSystem) -> Vec<f64> {
    system
        .coordinates
        .iter()
        .map(|coordinate| coordinate.position)
        .chain(
            system
                .coordinates
                .iter()
                .map(|coordinate| coordinate.velocity),
        )
        .collect()
}

pub(super) fn write_state(
    system: &mut MechanismSystem,
    state: &[f64],
) -> Result<(), MechanismError> {
    let dimension = system.coordinates.len();
    if state.len() != dimension * 2 {
        return Err(MechanismError::InvalidDefinition(
            "机构动力状态维数发生变化".to_string(),
        ));
    }
    for (index, coordinate) in system.coordinates.iter_mut().enumerate() {
        coordinate.position = state[index];
        coordinate.velocity = state[dimension + index];
    }
    Ok(())
}

pub(super) fn kinetic_energy(
    system: &MechanismSystem,
    tolerance: f64,
    options: DynamicIntegrationOptions,
) -> Result<f64, MechanismError> {
    let jacobians = kinematics::motion_jacobians(
        &system.component_poses,
        &system.joints,
        &system.coordinates,
        tolerance,
    )
    .map_err(MechanismError::InvalidDefinition)?;
    mass::kinetic_energy(system, &jacobians, options.mass_model)
}

fn index_of(
    indices: &BTreeMap<String, usize>,
    coordinate_id: &str,
) -> Result<usize, MechanismError> {
    indices
        .get(coordinate_id)
        .copied()
        .ok_or_else(|| MechanismError::MissingCoordinate(coordinate_id.to_string()))
}

fn coordinates_at_state(system: &MechanismSystem, state: &[f64]) -> Vec<GeneralizedCoordinate> {
    let dimension = system.coordinates.len();
    system
        .coordinates
        .iter()
        .enumerate()
        .map(|(index, coordinate)| {
            let mut coordinate = coordinate.clone();
            coordinate.position = state[index];
            coordinate.velocity = state[dimension + index];
            coordinate
        })
        .collect()
}

fn component_jacobian<'a>(
    jacobians: &'a [ComponentMotionJacobian],
    component_id: &str,
) -> Result<&'a ComponentMotionJacobian, MechanismError> {
    jacobians
        .iter()
        .find(|value| value.component_id == component_id)
        .ok_or_else(|| {
            MechanismError::InvalidDefinition(format!("动力载荷引用的组件不存在: {component_id}"))
        })
}

fn accumulate_wrench(
    result: &mut [f64],
    jacobian: &ComponentMotionJacobian,
    wrench: SpatialWrench,
) -> Result<(), MechanismError> {
    let projection = project_spatial_wrench(jacobian, wrench)?;
    if projection.len() != result.len() {
        return Err(MechanismError::InvalidDefinition(
            "空间载荷投影维数与机构广义坐标数不一致".to_string(),
        ));
    }
    for (target, value) in result.iter_mut().zip(projection) {
        *target += value;
    }
    Ok(())
}

fn nearly_equal(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1.0e-12 * left.abs().max(right.abs()).max(1.0)
}
