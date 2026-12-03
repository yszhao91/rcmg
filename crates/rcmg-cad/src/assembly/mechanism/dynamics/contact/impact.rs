//! 恢复系数驱动的速度级接触冲量。

use alloc::{collections::BTreeMap, format, string::ToString, vec, vec::Vec};

use rcmg_constraints::{BoundedLcpProblem, ProjectedGaussSeidelOptions, solve_bounded_lcp};

use super::{active_rows, dot};
use crate::assembly::mechanism::dynamics::{
    constrained,
    model::{DynamicContactImpulse, DynamicIntegrationOptions},
};
use crate::assembly::mechanism::{ContactKind, MechanismError, MechanismSystem, kinematics};

pub(in crate::assembly::mechanism::dynamics) fn resolve_impacts(
    system: &mut MechanismSystem,
    pre_projection_velocities: &[f64],
    time: f64,
    tolerance: f64,
    options: DynamicIntegrationOptions,
) -> Result<Vec<DynamicContactImpulse>, MechanismError> {
    let mut rows = active_rows(
        system,
        &system.coordinates,
        options.contact_activation_distance,
    )?;
    for row in &mut rows {
        row.normal_velocity = dot(&row.normal, pre_projection_velocities);
    }
    rows.retain(|row| row.normal_velocity < -options.contact_solver_tolerance);
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let jacobians = kinematics::motion_jacobians(
        &system.component_poses,
        &system.joints,
        &system.coordinates,
        tolerance,
    )
    .map_err(MechanismError::InvalidDefinition)?;
    let mut responses = Vec::with_capacity(rows.len());
    for row in &rows {
        responses.push(constrained::velocity_response(
            system,
            &system.coordinates,
            &jacobians,
            &row.normal,
            time,
            tolerance,
            options,
        )?);
    }
    let mut delassus = vec![0.0; rows.len() * rows.len()];
    for row in 0..rows.len() {
        for column in 0..rows.len() {
            delassus[row * rows.len() + column] = dot(&rows[row].normal, &responses[column]);
        }
    }
    let bias = rows
        .iter()
        .map(|row| (1.0 + row.restitution) * row.normal_velocity)
        .collect::<Vec<_>>();
    let problem = BoundedLcpProblem::new(
        rows.len(),
        delassus,
        bias,
        vec![0.0; rows.len()],
        vec![f64::INFINITY; rows.len()],
    )
    .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    let solution = solve_bounded_lcp(
        &problem,
        None,
        ProjectedGaussSeidelOptions {
            maximum_iterations: options.contact_solver_iterations,
            tolerance: options.contact_solver_tolerance,
            relaxation: options.contact_solver_relaxation,
            diagonal_tolerance: options.contact_solver_tolerance * 1.0e-3,
        },
    )
    .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    if !solution.converged {
        return Err(MechanismError::InvalidDefinition(format!(
            "碰撞冲量互补求解未收敛，违约量 {}",
            solution.complementarity_violation
        )));
    }
    for (response, impulse) in responses.iter().zip(&solution.variables) {
        for (coordinate, response) in system.coordinates.iter_mut().zip(response) {
            coordinate.velocity += impulse * response;
        }
    }
    let mut report = rows
        .iter()
        .zip(&solution.variables)
        .map(|(row, impulse)| DynamicContactImpulse {
            contact_id: row.id.clone(),
            time,
            normal_impulse: *impulse,
            friction_impulse: 0.0,
        })
        .collect::<Vec<_>>();
    report.extend(apply_friction_impulses(
        system,
        &rows,
        &solution.variables,
        time,
        tolerance,
        options,
    )?);
    Ok(report)
}

fn apply_friction_impulses(
    system: &mut MechanismSystem,
    rows: &[super::ContactRow],
    normal_impulses: &[f64],
    time: f64,
    tolerance: f64,
    options: DynamicIntegrationOptions,
) -> Result<Vec<DynamicContactImpulse>, MechanismError> {
    let indices = system
        .coordinates
        .iter()
        .enumerate()
        .map(|(index, coordinate)| (coordinate.id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let jacobians = kinematics::motion_jacobians(
        &system.component_poses,
        &system.joints,
        &system.coordinates,
        tolerance,
    )
    .map_err(MechanismError::InvalidDefinition)?;
    let mut report = Vec::new();
    for contact in system.contacts.iter().filter(|contact| contact.enabled) {
        let ContactKind::CoulombFriction {
            coordinate_id,
            static_coefficient,
            dynamic_coefficient,
        } = &contact.kind
        else {
            continue;
        };
        let index = indices
            .get(coordinate_id)
            .copied()
            .ok_or_else(|| MechanismError::MissingCoordinate(coordinate_id.clone()))?;
        let normal_impulse = rows
            .iter()
            .zip(normal_impulses)
            .map(|(row, impulse)| row.normal[index].abs() * impulse)
            .sum::<f64>();
        if normal_impulse <= options.contact_solver_tolerance {
            continue;
        }
        let mut unit = vec![0.0; system.coordinates.len()];
        unit[index] = 1.0;
        let response = constrained::velocity_response(
            system,
            &system.coordinates,
            &jacobians,
            &unit,
            time,
            tolerance,
            options,
        )?;
        let effective_inverse_mass = response[index];
        if effective_inverse_mass <= options.contact_solver_tolerance {
            return Err(MechanismError::InvalidDefinition(format!(
                "摩擦约束 {} 的有效逆质量非正",
                contact.id
            )));
        }
        let required = -system.coordinates[index].velocity / effective_inverse_mass;
        let static_limit = static_coefficient.max(0.0) * normal_impulse;
        let impulse = if required.abs() <= static_limit {
            required
        } else {
            let dynamic_limit = dynamic_coefficient.max(0.0) * normal_impulse;
            required.clamp(-dynamic_limit, dynamic_limit)
        };
        for (coordinate, response) in system.coordinates.iter_mut().zip(response) {
            coordinate.velocity += impulse * response;
        }
        report.push(DynamicContactImpulse {
            contact_id: contact.id.clone(),
            time,
            normal_impulse: 0.0,
            friction_impulse: impulse,
        });
    }
    Ok(report)
}
