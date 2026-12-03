//! 接触事件感知的连续动力积分编排。

use alloc::{format, string::ToString, vec::Vec};

use rcmg_calculus::{OdeEvent, OdeOptions, OdeSolveError, OdeTermination, solve_rk45};

use super::{
    super::{MechanismError, MechanismSolver, MechanismSystem},
    contact::{self, ContactTelemetry},
    load::{continuous_derivative, state_from_system, write_state},
    model::{DynamicContactImpulse, DynamicIntegrationOptions},
};
use alloc::collections::BTreeMap;
use alloc::string::String;

pub(super) struct IntegrationAdvance {
    pub accepted_steps: usize,
    pub rejected_steps: usize,
    pub impacts: Vec<DynamicContactImpulse>,
}

pub(super) struct IntegrationAdvanceRequest<'a> {
    pub indices: &'a BTreeMap<String, usize>,
    pub start_time: f64,
    pub end_time: f64,
    pub solver: MechanismSolver,
    pub options: DynamicIntegrationOptions,
}

pub(super) fn advance(
    system: &mut MechanismSystem,
    request: IntegrationAdvanceRequest<'_>,
    telemetry: &mut ContactTelemetry,
) -> Result<IntegrationAdvance, MechanismError> {
    let IntegrationAdvanceRequest {
        indices,
        start_time,
        end_time,
        solver,
        options,
    } = request;
    let mut time = start_time;
    let mut accepted_steps = 0;
    let mut rejected_steps = 0;
    let mut impacts = Vec::new();
    let mut event_count = 0;
    while time < end_time {
        let events = contact::integration_events(
            system,
            &system.coordinates,
            options.contact_activation_distance,
        )?;
        let event_refs = events
            .iter()
            .map(|event| event as &dyn OdeEvent)
            .collect::<Vec<_>>();
        let state = state_from_system(system);
        let integration = solve_rk45(
            time,
            &state,
            end_time,
            |sample_time, state| {
                continuous_derivative(
                    system,
                    indices,
                    state,
                    sample_time,
                    solver.tolerance,
                    options,
                    telemetry,
                )
            },
            &event_refs,
            ode_options(time, end_time, options),
        )
        .map_err(map_ode_error)?;
        accepted_steps += integration.accepted_steps;
        rejected_steps += integration.rejected_steps;
        let sample = integration.samples.last().ok_or_else(|| {
            MechanismError::InvalidDefinition("RK45 未返回机构动力状态".to_string())
        })?;
        write_state(system, &sample.state)?;
        if integration.termination == OdeTermination::EndTime {
            time = end_time;
            continue;
        }
        if sample.time <= time + options.contact_event_time_tolerance {
            return Err(MechanismError::InvalidDefinition(
                "接触事件未取得时间推进，可能存在事件抖振".to_string(),
            ));
        }
        event_count += 1;
        if event_count > options.maximum_contact_events_per_interval {
            return Err(MechanismError::InvalidDefinition(
                "单个积分区间接触事件数量超过配置上限".to_string(),
            ));
        }
        let pre_projection_velocities = velocities(system);
        let projected = solver.evaluate(system, sample.time)?;
        system.coordinates = projected.coordinates;
        impacts.extend(contact::resolve_impacts(
            system,
            &pre_projection_velocities,
            sample.time,
            solver.tolerance,
            options,
        )?);
        time = sample.time;
    }
    Ok(IntegrationAdvance {
        accepted_steps,
        rejected_steps,
        impacts,
    })
}

fn ode_options(start: f64, end: f64, options: DynamicIntegrationOptions) -> OdeOptions {
    let interval = (end - start).abs();
    OdeOptions {
        absolute_tolerance: options.absolute_tolerance,
        relative_tolerance: options.relative_tolerance,
        initial_step: interval.min(options.maximum_internal_step),
        minimum_step: options.minimum_internal_step.min(interval),
        maximum_step: options.maximum_internal_step.min(interval),
        maximum_steps: options.maximum_internal_steps,
        event_time_tolerance: options.contact_event_time_tolerance,
        ..OdeOptions::default()
    }
}

fn map_ode_error(error: OdeSolveError<MechanismError>) -> MechanismError {
    match error {
        OdeSolveError::Evaluation(error) => error,
        other => MechanismError::InvalidDefinition(format!("机构连续动力积分失败：{other}")),
    }
}

fn velocities(system: &MechanismSystem) -> Vec<f64> {
    system
        .coordinates
        .iter()
        .map(|coordinate| coordinate.velocity)
        .collect()
}
