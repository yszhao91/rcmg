//! 与标量实现无关的机构传动和接触残差。

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use core::f64::consts::PI;

use rcmg_traits::DifferentiableScalar;

use super::{
    CamProfile, ContactKind, GearMesh, MechanismError, MechanismSystem, ProfilePoint,
    TransmissionKind,
};

pub(super) fn residuals<S: DifferentiableScalar>(
    system: &MechanismSystem,
    positions: &[S],
    indices: &BTreeMap<String, usize>,
) -> Result<Vec<S>, MechanismError> {
    residuals_impl(system, positions, indices, false)
}

pub(super) fn bilateral_residuals<S: DifferentiableScalar>(
    system: &MechanismSystem,
    positions: &[S],
    indices: &BTreeMap<String, usize>,
) -> Result<Vec<S>, MechanismError> {
    residuals_impl(system, positions, indices, true)
}

fn residuals_impl<S: DifferentiableScalar>(
    system: &MechanismSystem,
    positions: &[S],
    indices: &BTreeMap<String, usize>,
    bilateral_only: bool,
) -> Result<Vec<S>, MechanismError> {
    let mut result = Vec::new();
    for transmission in system.transmissions.iter().filter(|item| item.enabled) {
        let deadband = match &transmission.kind {
            TransmissionKind::Gear { backlash, .. }
            | TransmissionKind::RackPinion { backlash, .. }
            | TransmissionKind::Screw { backlash, .. } => *backlash,
            TransmissionKind::Chain { slack, .. } => *slack,
            _ => 0.0,
        }
        .max(0.0);
        if bilateral_only && deadband > 0.0 {
            continue;
        }
        for (output, target) in expected_position(&transmission.kind, positions, indices)? {
            let error = positions[index(indices, &output)?].clone() - target;
            result.push(deadband_residual(error, deadband));
        }
    }
    for contact in system.contacts.iter().filter(|item| item.enabled) {
        if bilateral_only
            && !matches!(
                &contact.kind,
                ContactKind::Clutch { engaged: true, .. }
                    | ContactKind::Brake { engaged: true, .. }
            )
        {
            continue;
        }
        let residual = match &contact.kind {
            ContactKind::JointLimit {
                coordinate_id,
                minimum,
                maximum,
                ..
            } => {
                let value = positions[index(indices, coordinate_id)?].clone();
                if value.value() < *minimum {
                    value - S::constant(*minimum)
                } else if value.value() > *maximum {
                    value - S::constant(*maximum)
                } else {
                    S::constant(0.0)
                }
            }
            ContactKind::UnilateralStop {
                coordinate_id,
                minimum_gap,
            } => {
                let gap =
                    positions[index(indices, coordinate_id)?].clone() - S::constant(*minimum_gap);
                if gap.value() < 0.0 {
                    gap
                } else {
                    S::constant(0.0)
                }
            }
            ContactKind::Backlash {
                first,
                second,
                clearance,
            } => {
                let delta = positions[index(indices, second)?].clone()
                    - positions[index(indices, first)?].clone();
                deadband_residual(delta, clearance.max(0.0) * 0.5)
            }
            ContactKind::Clutch {
                input,
                output,
                ratio,
                engaged,
            } if *engaged => {
                positions[index(indices, output)?].clone()
                    - S::constant(*ratio) * positions[index(indices, input)?].clone()
            }
            ContactKind::Brake {
                coordinate_id,
                lock_position,
                engaged,
            } if *engaged => {
                positions[index(indices, coordinate_id)?].clone() - S::constant(*lock_position)
            }
            ContactKind::Clutch { .. }
            | ContactKind::Brake { .. }
            | ContactKind::CoulombFriction { .. } => S::constant(0.0),
        };
        result.push(residual);
    }
    Ok(result)
}

pub(super) fn expected_position<S: DifferentiableScalar>(
    kind: &TransmissionKind,
    positions: &[S],
    indices: &BTreeMap<String, usize>,
) -> Result<Vec<(String, S)>, MechanismError> {
    let position =
        |id: &str| -> Result<S, MechanismError> { Ok(positions[index(indices, id)?].clone()) };
    let output = match kind {
        TransmissionKind::Gear {
            input_angle,
            output_angle,
            input_teeth,
            output_teeth,
            mesh,
            phase,
            ..
        } => {
            positive_teeth(*input_teeth, *output_teeth)?;
            let sign = if matches!(mesh, GearMesh::External) {
                -1.0
            } else {
                1.0
            };
            alloc::vec![(
                output_angle.clone(),
                affine(
                    position(input_angle)?,
                    sign * f64::from(*input_teeth) / f64::from(*output_teeth),
                    *phase
                )
            )]
        }
        TransmissionKind::RackPinion {
            angle,
            displacement,
            pitch_radius,
            direction,
            offset,
            ..
        } => {
            positive(*pitch_radius, "齿条节圆半径")?;
            alloc::vec![(
                displacement.clone(),
                affine(position(angle)?, direction * pitch_radius, *offset)
            )]
        }
        TransmissionKind::Screw {
            angle,
            displacement,
            lead,
            right_handed,
            offset,
            ..
        } => {
            positive(lead.abs(), "丝杠导程")?;
            let sign = if *right_handed { 1.0 } else { -1.0 };
            alloc::vec![(
                displacement.clone(),
                affine(position(angle)?, sign * lead / (2.0 * PI), *offset)
            )]
        }
        TransmissionKind::Belt {
            driver_angle,
            driven_angle,
            driver_radius,
            driven_radius,
            crossed,
            phase,
            slip_ratio,
            ..
        } => {
            positive(*driver_radius, "主动轮半径")?;
            positive(*driven_radius, "从动轮半径")?;
            if !(0.0..1.0).contains(slip_ratio) {
                return Err(MechanismError::InvalidDefinition(
                    "皮带滑移率必须位于 [0,1)".to_string(),
                ));
            }
            let sign = if *crossed { -1.0 } else { 1.0 };
            alloc::vec![(
                driven_angle.clone(),
                affine(
                    position(driver_angle)?,
                    sign * driver_radius / driven_radius * (1.0 - slip_ratio),
                    *phase
                )
            )]
        }
        TransmissionKind::Chain {
            driver_angle,
            driven_angle,
            driver_teeth,
            driven_teeth,
            reverse,
            phase,
            ..
        } => {
            positive_teeth(*driver_teeth, *driven_teeth)?;
            let sign = if *reverse { -1.0 } else { 1.0 };
            alloc::vec![(
                driven_angle.clone(),
                affine(
                    position(driver_angle)?,
                    sign * f64::from(*driver_teeth) / f64::from(*driven_teeth),
                    *phase
                )
            )]
        }
        TransmissionKind::Universal {
            input_angle,
            output_angle,
            shaft_angle,
            phase,
        } => {
            let angle = position(input_angle)?;
            let numerator = angle.clone().sin() * S::constant(libm::cos(*shaft_angle));
            let denominator = angle.cos();
            alloc::vec![(
                output_angle.clone(),
                numerator.atan2(denominator) + S::constant(*phase)
            )]
        }
        TransmissionKind::Planetary {
            sun_angle,
            ring_angle,
            carrier_angle,
            sun_teeth,
            ring_teeth,
            phase,
        } => {
            positive_teeth(*sun_teeth, *ring_teeth)?;
            let total = f64::from(*sun_teeth + *ring_teeth);
            let target = (S::constant(f64::from(*sun_teeth)) * position(sun_angle)?
                + S::constant(f64::from(*ring_teeth)) * position(ring_angle)?)
                / S::constant(total)
                + S::constant(*phase);
            alloc::vec![(carrier_angle.clone(), target)]
        }
        TransmissionKind::Differential {
            input_angle,
            left_output_angle,
            right_output_angle,
            final_drive_ratio,
            phase,
        } => {
            positive(final_drive_ratio.abs(), "差速器主减速比")?;
            let center = affine(position(input_angle)?, *final_drive_ratio, *phase);
            let target = S::constant(2.0) * center - position(left_output_angle)?;
            alloc::vec![(right_output_angle.clone(), target)]
        }
        TransmissionKind::LinearCoupler {
            input,
            output,
            ratio,
            offset,
        } => {
            alloc::vec![(output.clone(), affine(position(input)?, *ratio, *offset))]
        }
        TransmissionKind::CamFollower {
            cam_angle,
            follower,
            profile,
            offset,
        } => {
            alloc::vec![(
                follower.clone(),
                profile_value(profile, position(cam_angle)?)? + S::constant(*offset)
            )]
        }
    };
    Ok(output)
}

fn profile_value<S: DifferentiableScalar>(
    profile: &CamProfile,
    angle: S,
) -> Result<S, MechanismError> {
    match profile {
        CamProfile::Harmonic {
            base,
            lift,
            start_angle,
            sweep_angle,
        } => {
            positive(sweep_angle.abs(), "凸轮行程角")?;
            let raw = (angle - S::constant(*start_angle)) / S::constant(*sweep_angle);
            let unit = clamp_scalar(raw, 0.0, 1.0);
            Ok(S::constant(*base)
                + S::constant(0.5 * lift) * (S::constant(1.0) - (S::constant(PI) * unit).cos()))
        }
        CamProfile::Table { samples, periodic } => profile_table(samples, *periodic, angle),
    }
}

fn profile_table<S: DifferentiableScalar>(
    samples: &[ProfilePoint],
    periodic: bool,
    angle: S,
) -> Result<S, MechanismError> {
    if samples.is_empty() {
        return Err(MechanismError::InvalidDefinition(
            "凸轮轮廓表不能为空".to_string(),
        ));
    }
    if samples
        .windows(2)
        .any(|pair| pair[0].angle >= pair[1].angle)
    {
        return Err(MechanismError::InvalidDefinition(
            "凸轮轮廓角度必须严格递增".to_string(),
        ));
    }
    if samples.len() == 1 {
        return Ok(S::constant(samples[0].displacement));
    }
    let first = samples[0];
    let last = samples[samples.len() - 1];
    let numeric = if periodic {
        first.angle + (angle.value() - first.angle).rem_euclid(last.angle - first.angle)
    } else {
        angle.value().clamp(first.angle, last.angle)
    };
    let original = angle.value();
    let adjusted = if numeric == original {
        angle
    } else {
        angle + S::constant(numeric - original)
    };
    let at = samples
        .windows(2)
        .position(|pair| numeric >= pair[0].angle && numeric <= pair[1].angle)
        .unwrap_or(samples.len() - 2);
    let left = samples[at];
    let right = samples[at + 1];
    let unit = (adjusted - S::constant(left.angle)) / S::constant(right.angle - left.angle);
    Ok(S::constant(left.displacement) + S::constant(right.displacement - left.displacement) * unit)
}

fn deadband_residual<S: DifferentiableScalar>(error: S, deadband: f64) -> S {
    if deadband <= 0.0 {
        error
    } else if error.value().abs() <= deadband {
        S::constant(0.0)
    } else {
        let sign = if error.value() < 0.0 { -1.0 } else { 1.0 };
        S::constant(sign) * (error.abs_value() - S::constant(deadband))
    }
}

fn clamp_scalar<S: DifferentiableScalar>(value: S, minimum: f64, maximum: f64) -> S {
    if value.value() < minimum {
        S::constant(minimum)
    } else if value.value() > maximum {
        S::constant(maximum)
    } else {
        value
    }
}

fn affine<S: DifferentiableScalar>(value: S, ratio: f64, offset: f64) -> S {
    value * S::constant(ratio) + S::constant(offset)
}

fn index(indices: &BTreeMap<String, usize>, id: &str) -> Result<usize, MechanismError> {
    indices
        .get(id)
        .copied()
        .ok_or_else(|| MechanismError::MissingCoordinate(id.to_string()))
}

fn positive(value: f64, label: &str) -> Result<(), MechanismError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(MechanismError::InvalidDefinition(alloc::format!(
            "{label}必须为正有限数"
        )))
    }
}

fn positive_teeth(first: u32, second: u32) -> Result<(), MechanismError> {
    if first > 0 && second > 0 {
        Ok(())
    } else {
        Err(MechanismError::InvalidDefinition(
            "传动齿数必须大于零".to_string(),
        ))
    }
}
