//! 广义坐标接触边界的 ODE 零点事件。

use alloc::{string::String, vec::Vec};

use rcmg_calculus::{EventDirection, OdeEvent};

use super::active_rows;
use crate::assembly::mechanism::{GeneralizedCoordinate, MechanismError, MechanismSystem};

/// 一个仿射接触间隙事件 `g(q)=offset+normal*q`。
pub(in crate::assembly::mechanism::dynamics) struct ContactBoundaryEvent {
    name: String,
    normal: Vec<f64>,
    offset: f64,
}

impl OdeEvent for ContactBoundaryEvent {
    fn name(&self) -> &str {
        &self.name
    }

    fn value(&self, _time: f64, state: &[f64]) -> f64 {
        self.offset
            + self
                .normal
                .iter()
                .zip(state)
                .map(|(normal, position)| normal * position)
                .sum::<f64>()
    }

    fn direction(&self) -> EventDirection {
        EventDirection::Falling
    }

    fn terminal(&self) -> bool {
        true
    }
}

pub(in crate::assembly::mechanism::dynamics) fn integration_events(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    activation_distance: f64,
) -> Result<Vec<ContactBoundaryEvent>, MechanismError> {
    let positions = coordinates
        .iter()
        .map(|coordinate| coordinate.position)
        .collect::<Vec<_>>();
    Ok(active_rows(system, coordinates, f64::INFINITY)?
        .into_iter()
        .filter(|row| row.gap > activation_distance)
        .map(|row| ContactBoundaryEvent {
            name: row.id,
            offset: row.gap
                - row
                    .normal
                    .iter()
                    .zip(&positions)
                    .map(|(normal, position)| normal * position)
                    .sum::<f64>(),
            normal: row.normal,
        })
        .collect())
}
