use alloc::{collections::BTreeMap, string::ToString, vec::Vec};

use super::super::{MechanismError, MechanismSolver, MechanismSystem};
use super::{
    contact::{self, ContactTelemetry},
    integration,
    load::{
        apply_generalized_impulses, coordinate_indices, integration_boundaries, kinetic_energy,
        unsupported_load_diagnostics,
    },
    mass,
    model::{
        DynamicContactDiagnostics, DynamicContactHistory, DynamicContactHistorySample,
        DynamicFrame, DynamicIntegrationOptions, DynamicSimulation,
    },
};

/// 自适应连续积分和机构约束投影组成的动力执行器。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicSimulator {
    /// 确定性输出帧间隔。
    pub time_step: f64,
    /// 每个输出帧和冲量边界使用的机构约束投影器。
    pub solver: MechanismSolver,
}

impl DynamicSimulator {
    /// 使用默认 RK45 精度配置执行动力研究。
    pub fn simulate(
        &self,
        source: &MechanismSystem,
        start_time: f64,
        end_time: f64,
    ) -> Result<DynamicSimulation, MechanismError> {
        let mut options = DynamicIntegrationOptions::default();
        options.maximum_internal_step = options.maximum_internal_step.min(self.time_step);
        self.simulate_with_options(source, start_time, end_time, options)
    }

    /// 使用显式积分精度配置执行动力研究。
    pub fn simulate_with_options(
        &self,
        source: &MechanismSystem,
        start_time: f64,
        end_time: f64,
        options: DynamicIntegrationOptions,
    ) -> Result<DynamicSimulation, MechanismError> {
        validate(self.time_step, start_time, end_time, options)?;
        mass::validate_system(source)?;
        let output_steps = ((end_time - start_time) / self.time_step).ceil() as usize;
        if output_steps > 1_000_000 {
            return Err(MechanismError::InvalidDefinition(
                "单次动力研究不能超过 1000000 个输出帧".to_string(),
            ));
        }
        let mut system = source.clone();
        let indices = coordinate_indices(&system);
        let mut frames = Vec::with_capacity(output_steps.saturating_add(1));
        let diagnostics = unsupported_load_diagnostics(&system);
        let initial_projection = self.solver.evaluate(&system, start_time)?;
        system.coordinates = initial_projection.coordinates;
        apply_generalized_impulses(
            &mut system,
            &indices,
            start_time,
            self.solver.tolerance,
            options,
        )?;
        let pre_projection_velocities = velocities(&system);
        let initial_projection = self.solver.evaluate(&system, start_time)?;
        system.coordinates = initial_projection.coordinates;
        let initial_impulses = contact::resolve_impacts(
            &mut system,
            &pre_projection_velocities,
            start_time,
            self.solver.tolerance,
            options,
        )?;
        let initial = self.solver.evaluate(&system, start_time)?;
        system.coordinates = initial.coordinates.clone();
        let initial_contact = DynamicContactDiagnostics {
            impulses: initial_impulses,
            ..DynamicContactDiagnostics::default()
        };
        frames.push(DynamicFrame {
            time: start_time,
            kinetic_energy: kinetic_energy(&system, self.solver.tolerance, options)?,
            evaluation: initial,
            contact: initial_contact,
        });

        let mut accepted_internal_steps = 0;
        let mut rejected_internal_steps = 0;
        let mut previous = start_time;
        let mut contact_telemetry = ContactTelemetry::default();
        for output_index in 1..=output_steps {
            let output_time = (start_time + self.time_step * output_index as f64).min(end_time);
            if output_time <= previous {
                break;
            }
            contact_telemetry.begin_interval();
            let mut contact_impulses = Vec::new();
            for boundary in integration_boundaries(&system, previous, output_time)? {
                let advance = integration::advance(
                    &mut system,
                    integration::IntegrationAdvanceRequest {
                        indices: &indices,
                        start_time: previous,
                        end_time: boundary,
                        solver: self.solver,
                        options,
                    },
                    &mut contact_telemetry,
                )?;
                accepted_internal_steps += advance.accepted_steps;
                rejected_internal_steps += advance.rejected_steps;
                contact_impulses.extend(advance.impacts);
                apply_generalized_impulses(
                    &mut system,
                    &indices,
                    boundary,
                    self.solver.tolerance,
                    options,
                )?;
                let pre_projection_velocities = velocities(&system);
                let projected = self.solver.evaluate(&system, boundary)?;
                system.coordinates = projected.coordinates;
                contact_impulses.extend(contact::resolve_impacts(
                    &mut system,
                    &pre_projection_velocities,
                    boundary,
                    self.solver.tolerance,
                    options,
                )?);
                previous = boundary;
            }
            let evaluation = self.solver.evaluate(&system, output_time)?;
            system.coordinates = evaluation.coordinates.clone();
            frames.push(DynamicFrame {
                time: output_time,
                kinetic_energy: kinetic_energy(&system, self.solver.tolerance, options)?,
                evaluation,
                contact: contact_telemetry.finish_interval(contact_impulses),
            });
            previous = output_time;
        }
        let contact_history = build_contact_history(&frames);
        Ok(DynamicSimulation {
            frames,
            diagnostics,
            accepted_internal_steps,
            rejected_internal_steps,
            contact_history,
        })
    }
}

fn velocities(system: &MechanismSystem) -> Vec<f64> {
    system
        .coordinates
        .iter()
        .map(|coordinate| coordinate.velocity)
        .collect()
}

fn build_contact_history(frames: &[DynamicFrame]) -> Vec<DynamicContactHistory> {
    let mut history = BTreeMap::<alloc::string::String, Vec<DynamicContactHistorySample>>::new();
    for frame in frames {
        for reaction in &frame.contact.reactions {
            history
                .entry(reaction.contact_id.clone())
                .or_default()
                .push(DynamicContactHistorySample {
                    time: frame.time,
                    normal_force: reaction.normal_force,
                    normal_impulse: 0.0,
                    friction_impulse: 0.0,
                });
        }
        for impulse in &frame.contact.impulses {
            history.entry(impulse.contact_id.clone()).or_default().push(
                DynamicContactHistorySample {
                    time: impulse.time,
                    normal_force: 0.0,
                    normal_impulse: impulse.normal_impulse,
                    friction_impulse: impulse.friction_impulse,
                },
            );
        }
    }
    history
        .into_iter()
        .map(|(contact_id, samples)| DynamicContactHistory {
            contact_id,
            samples,
        })
        .collect()
}

fn validate(
    output_step: f64,
    start_time: f64,
    end_time: f64,
    options: DynamicIntegrationOptions,
) -> Result<(), MechanismError> {
    let positive = [
        output_step,
        options.absolute_tolerance,
        options.relative_tolerance,
        options.minimum_internal_step,
        options.maximum_internal_step,
    ]
    .into_iter()
    .all(|value| value.is_finite() && value > 0.0);
    if !positive
        || !start_time.is_finite()
        || !end_time.is_finite()
        || end_time < start_time
        || options.minimum_internal_step > options.maximum_internal_step
        || options.maximum_internal_steps == 0
        || !options.mass_matrix_regularization.is_finite()
        || options.mass_matrix_regularization < 0.0
        || !options.constraint_stabilization_frequency.is_finite()
        || options.constraint_stabilization_frequency < 0.0
        || !options.constraint_stabilization_damping_ratio.is_finite()
        || options.constraint_stabilization_damping_ratio < 0.0
        || !options.constraint_regularization.is_finite()
        || options.constraint_regularization < 0.0
        || !options.constraint_derivative_step.is_finite()
        || options.constraint_derivative_step <= 0.0
        || !options.contact_activation_distance.is_finite()
        || options.contact_activation_distance < 0.0
        || !options.contact_stabilization_frequency.is_finite()
        || options.contact_stabilization_frequency < 0.0
        || !options.contact_stabilization_damping_ratio.is_finite()
        || options.contact_stabilization_damping_ratio < 0.0
        || options.contact_solver_iterations == 0
        || !options.contact_solver_tolerance.is_finite()
        || options.contact_solver_tolerance <= 0.0
        || !options.contact_solver_relaxation.is_finite()
        || !(0.0..2.0).contains(&options.contact_solver_relaxation)
        || options.maximum_contact_events_per_interval == 0
        || !options.contact_event_time_tolerance.is_finite()
        || options.contact_event_time_tolerance <= 0.0
    {
        return Err(MechanismError::InvalidDefinition(
            "机构动力研究时间或积分配置无效".to_string(),
        ));
    }
    Ok(())
}
