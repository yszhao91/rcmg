//! 广义坐标单边接触、回差和库仑摩擦互补求解。

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use rcmg_constraints::{BoundedLcpProblem, ProjectedGaussSeidelOptions, solve_bounded_lcp};

use super::{
    super::{
        ComponentMotionJacobian, ContactKind, GeneralizedCoordinate, MechanismError,
        MechanismSystem,
    },
    constrained,
    model::DynamicIntegrationOptions,
};

mod event;
mod impact;
use super::model::{DynamicContactDiagnostics, DynamicContactReaction};
pub(super) use event::integration_events;
pub(super) use impact::resolve_impacts;

pub(super) struct ContactRow {
    pub id: String,
    pub normal: Vec<f64>,
    pub gap: f64,
    pub normal_velocity: f64,
    pub restitution: f64,
}

#[derive(Default)]
pub(super) struct ContactTelemetry {
    diagnostics: DynamicContactDiagnostics,
    warm_start: BTreeMap<String, f64>,
}

impl ContactTelemetry {
    pub fn begin_interval(&mut self) {
        self.diagnostics = DynamicContactDiagnostics::default();
    }

    pub fn finish_interval(
        &mut self,
        impulses: Vec<super::model::DynamicContactImpulse>,
    ) -> DynamicContactDiagnostics {
        self.diagnostics.impulses = impulses;
        core::mem::take(&mut self.diagnostics)
    }

    fn initial(&self, rows: &[ContactRow]) -> Vec<f64> {
        rows.iter()
            .map(|row| self.warm_start.get(&row.id).copied().unwrap_or(0.0))
            .collect()
    }
}

pub(super) struct ContactAccelerationRequest<'a> {
    pub system: &'a MechanismSystem,
    pub coordinates: &'a [GeneralizedCoordinate],
    pub jacobians: &'a [ComponentMotionJacobian],
    pub generalized_forces: &'a [f64],
    pub time: f64,
    pub tolerance: f64,
    pub options: DynamicIntegrationOptions,
}

pub(super) fn acceleration(
    request: ContactAccelerationRequest<'_>,
    telemetry: &mut ContactTelemetry,
) -> Result<Vec<f64>, MechanismError> {
    let ContactAccelerationRequest {
        system,
        coordinates,
        jacobians,
        generalized_forces,
        time,
        tolerance,
        options,
    } = request;
    let rows = active_rows(system, coordinates, options.contact_activation_distance)?;
    let initial = telemetry.initial(&rows);
    let first = solve_normal(NormalSolveRequest {
        system,
        coordinates,
        jacobians,
        generalized_forces,
        rows: &rows,
        time,
        tolerance,
        options,
        initial: Some(&initial),
    })?;
    let friction = friction_forces(
        system,
        coordinates,
        &rows,
        &first.multipliers,
        generalized_forces,
    )?;
    if friction
        .iter()
        .all(|value| value.abs() <= options.contact_solver_tolerance)
    {
        update_telemetry(telemetry, &rows, &first);
        return Ok(first.acceleration);
    }
    let forces = generalized_forces
        .iter()
        .zip(friction)
        .map(|(force, friction)| force + friction)
        .collect::<Vec<_>>();
    let result = solve_normal(NormalSolveRequest {
        system,
        coordinates,
        jacobians,
        generalized_forces: &forces,
        rows: &rows,
        time,
        tolerance,
        options,
        initial: Some(&first.multipliers),
    })?;
    update_telemetry(telemetry, &rows, &result);
    Ok(result.acceleration)
}

struct NormalSolve {
    acceleration: Vec<f64>,
    multipliers: Vec<f64>,
    iterations: usize,
    violation: f64,
}

struct NormalSolveRequest<'a> {
    system: &'a MechanismSystem,
    coordinates: &'a [GeneralizedCoordinate],
    jacobians: &'a [ComponentMotionJacobian],
    generalized_forces: &'a [f64],
    rows: &'a [ContactRow],
    time: f64,
    tolerance: f64,
    options: DynamicIntegrationOptions,
    initial: Option<&'a [f64]>,
}

fn solve_normal(request: NormalSolveRequest<'_>) -> Result<NormalSolve, MechanismError> {
    let NormalSolveRequest {
        system,
        coordinates,
        jacobians,
        generalized_forces,
        rows,
        time,
        tolerance,
        options,
        initial,
    } = request;
    let free = constrained::acceleration(
        system,
        coordinates,
        jacobians,
        generalized_forces,
        time,
        tolerance,
        options,
    )?;
    if rows.is_empty() {
        return Ok(NormalSolve {
            acceleration: free,
            multipliers: Vec::new(),
            iterations: 0,
            violation: 0.0,
        });
    }
    let zero = vec![0.0; coordinates.len()];
    let zero_response = constrained::acceleration(
        system,
        coordinates,
        jacobians,
        &zero,
        time,
        tolerance,
        options,
    )?;
    let mut responses = Vec::with_capacity(rows.len());
    for row in rows {
        let response = constrained::acceleration(
            system,
            coordinates,
            jacobians,
            &row.normal,
            time,
            tolerance,
            options,
        )?;
        responses.push(
            response
                .iter()
                .zip(&zero_response)
                .map(|(response, zero)| response - zero)
                .collect::<Vec<_>>(),
        );
    }
    let mut delassus = vec![0.0; rows.len() * rows.len()];
    for row in 0..rows.len() {
        for column in 0..rows.len() {
            delassus[row * rows.len() + column] = dot(&rows[row].normal, &responses[column]);
        }
    }
    let frequency = options.contact_stabilization_frequency;
    let damping = options.contact_stabilization_damping_ratio;
    let bias = rows
        .iter()
        .map(|row| {
            dot(&row.normal, &free)
                + 2.0 * damping * frequency * row.normal_velocity
                + frequency * frequency * row.gap.min(0.0)
        })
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
        initial,
        ProjectedGaussSeidelOptions {
            maximum_iterations: options.contact_solver_iterations,
            tolerance: options.contact_solver_tolerance,
            relaxation: options.contact_solver_relaxation,
            diagonal_tolerance: options.contact_solver_tolerance * 1.0e-3,
        },
    )
    .map_err(|error| MechanismError::InvalidDefinition(error.to_string()))?;
    if !solution.converged {
        let identifiers = rows
            .iter()
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(MechanismError::InvalidDefinition(format!(
            "接触互补求解未收敛，违约量 {}，活动接触：{identifiers}",
            solution.complementarity_violation
        )));
    }
    let mut acceleration = free;
    for (response, multiplier) in responses.iter().zip(&solution.variables) {
        for (value, response) in acceleration.iter_mut().zip(response) {
            *value += multiplier * response;
        }
    }
    Ok(NormalSolve {
        acceleration,
        multipliers: solution.variables,
        iterations: solution.iterations,
        violation: solution.complementarity_violation,
    })
}

pub(super) fn active_rows(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    activation: f64,
) -> Result<Vec<ContactRow>, MechanismError> {
    let indices = coordinates
        .iter()
        .enumerate()
        .map(|(index, coordinate)| (coordinate.id.as_str(), index))
        .collect::<BTreeMap<_, _>>();
    let mut rows = Vec::new();
    for contact in system.contacts.iter().filter(|contact| contact.enabled) {
        match &contact.kind {
            ContactKind::JointLimit {
                coordinate_id,
                minimum,
                maximum,
                restitution,
            } => {
                let index = index(&indices, coordinate_id)?;
                push_row(
                    &mut rows,
                    ContactRowRequest {
                        id: alloc::format!("{}:minimum", contact.id),
                        coordinates,
                        normal: ContactNormal::Single { index, sign: 1.0 },
                        gap: coordinates[index].position - minimum,
                        restitution: *restitution,
                        activation,
                    },
                );
                push_row(
                    &mut rows,
                    ContactRowRequest {
                        id: alloc::format!("{}:maximum", contact.id),
                        coordinates,
                        normal: ContactNormal::Single { index, sign: -1.0 },
                        gap: maximum - coordinates[index].position,
                        restitution: *restitution,
                        activation,
                    },
                );
            }
            ContactKind::UnilateralStop {
                coordinate_id,
                minimum_gap,
            } => {
                let index = index(&indices, coordinate_id)?;
                push_row(
                    &mut rows,
                    ContactRowRequest {
                        id: contact.id.clone(),
                        coordinates,
                        normal: ContactNormal::Single { index, sign: 1.0 },
                        gap: coordinates[index].position - minimum_gap,
                        restitution: 0.0,
                        activation,
                    },
                );
            }
            ContactKind::Backlash {
                first,
                second,
                clearance,
            } => {
                let first = index(&indices, first)?;
                let second = index(&indices, second)?;
                let half = 0.5 * clearance.max(0.0);
                let delta = coordinates[second].position - coordinates[first].position;
                push_row(
                    &mut rows,
                    ContactRowRequest {
                        id: alloc::format!("{}:positive", contact.id),
                        coordinates,
                        normal: ContactNormal::Pair {
                            first,
                            first_sign: 1.0,
                            second,
                            second_sign: -1.0,
                        },
                        gap: half - delta,
                        restitution: 0.0,
                        activation,
                    },
                );
                push_row(
                    &mut rows,
                    ContactRowRequest {
                        id: alloc::format!("{}:negative", contact.id),
                        coordinates,
                        normal: ContactNormal::Pair {
                            first,
                            first_sign: -1.0,
                            second,
                            second_sign: 1.0,
                        },
                        gap: half + delta,
                        restitution: 0.0,
                        activation,
                    },
                );
            }
            ContactKind::Clutch { .. }
            | ContactKind::Brake { .. }
            | ContactKind::CoulombFriction { .. } => {}
        }
    }
    Ok(rows)
}

fn friction_forces(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    rows: &[ContactRow],
    multipliers: &[f64],
    applied: &[f64],
) -> Result<Vec<f64>, MechanismError> {
    let indices = coordinates
        .iter()
        .enumerate()
        .map(|(index, coordinate)| (coordinate.id.as_str(), index))
        .collect::<BTreeMap<_, _>>();
    let mut result = vec![0.0; coordinates.len()];
    for contact in system.contacts.iter().filter(|contact| contact.enabled) {
        let ContactKind::CoulombFriction {
            coordinate_id,
            static_coefficient,
            dynamic_coefficient,
        } = &contact.kind
        else {
            continue;
        };
        let index = index(&indices, coordinate_id)?;
        let normal_force = rows
            .iter()
            .zip(multipliers)
            .map(|(row, multiplier)| row.normal[index].abs() * multiplier)
            .sum::<f64>();
        if coordinates[index].velocity.abs() > 1.0e-8 {
            result[index] =
                -dynamic_coefficient.max(0.0) * normal_force * coordinates[index].velocity.signum();
        } else {
            let limit = static_coefficient.max(0.0) * normal_force;
            result[index] = (-applied[index]).clamp(-limit, limit);
        }
    }
    Ok(result)
}

enum ContactNormal {
    Single {
        index: usize,
        sign: f64,
    },
    Pair {
        first: usize,
        first_sign: f64,
        second: usize,
        second_sign: f64,
    },
}

struct ContactRowRequest<'a> {
    id: String,
    coordinates: &'a [GeneralizedCoordinate],
    normal: ContactNormal,
    gap: f64,
    restitution: f64,
    activation: f64,
}

fn push_row(rows: &mut Vec<ContactRow>, request: ContactRowRequest<'_>) {
    let ContactRowRequest {
        id,
        coordinates,
        normal: specification,
        gap,
        restitution,
        activation,
    } = request;
    if gap > activation {
        return;
    }
    let mut normal = vec![0.0; coordinates.len()];
    let normal_velocity = match specification {
        ContactNormal::Single { index, sign } => {
            normal[index] = sign;
            sign * coordinates[index].velocity
        }
        ContactNormal::Pair {
            first,
            first_sign,
            second,
            second_sign,
        } => {
            normal[first] = first_sign;
            normal[second] = second_sign;
            dot(
                &normal,
                &coordinates
                    .iter()
                    .map(|coordinate| coordinate.velocity)
                    .collect::<Vec<_>>(),
            )
        }
    };
    rows.push(ContactRow {
        id,
        normal,
        gap,
        normal_velocity,
        restitution: restitution.clamp(0.0, 1.0),
    });
}
fn index(indices: &BTreeMap<&str, usize>, id: &str) -> Result<usize, MechanismError> {
    indices
        .get(id)
        .copied()
        .ok_or_else(|| MechanismError::MissingCoordinate(id.into()))
}
pub(super) fn dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter()
        .zip(right)
        .map(|(left, right)| left * right)
        .sum()
}

fn update_telemetry(telemetry: &mut ContactTelemetry, rows: &[ContactRow], result: &NormalSolve) {
    telemetry.diagnostics.reactions = rows
        .iter()
        .zip(&result.multipliers)
        .map(|(row, multiplier)| DynamicContactReaction {
            contact_id: row.id.clone(),
            normal_force: *multiplier,
        })
        .collect();
    telemetry.diagnostics.maximum_iterations = telemetry
        .diagnostics
        .maximum_iterations
        .max(result.iterations);
    telemetry.diagnostics.maximum_complementarity_violation = telemetry
        .diagnostics
        .maximum_complementarity_violation
        .max(result.violation);
    telemetry
        .warm_start
        .retain(|identifier, _| rows.iter().any(|row| &row.id == identifier));
    for (row, multiplier) in rows.iter().zip(&result.multipliers) {
        telemetry.warm_start.insert(row.id.clone(), *multiplier);
    }
}
