//! 广义坐标传动图求解与诊断。

use super::constraint_manifold;
use super::differential;
use super::kinematics;
use super::nonlinear;
use super::residual_report;
use super::{
    CamProfile, ContactKind, GearMesh, GeneralizedCoordinate, MechanismSystem, MotionState,
    ProfilePoint, TransmissionKind, evaluate_motion_law,
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::f64::consts::PI;

/// 单个传动约束的最终残差。
#[derive(Debug, Clone, PartialEq)]
pub struct TransmissionResidual {
    /// 传动关系稳定标识。
    pub transmission_id: String,
    /// 传动方程的最终标量残差。
    pub residual: f64,
}

/// 闭环关节在平移和旋转空间中的不一致量。
#[derive(Debug, Clone, PartialEq)]
pub struct JointClosureResidual {
    /// 运动副稳定标识。
    pub joint_id: String,
    /// 两侧坐标架的平移闭合残差范数。
    pub translation_residual: f64,
    /// 两侧坐标架的旋转闭合残差范数。
    pub rotation_residual: f64,
}

/// 一次机构学采样的完整结果。
#[derive(Debug, Clone, PartialEq)]
pub struct MechanismEvaluation {
    /// 采样时间。
    pub time: f64,
    /// 全部残差是否达到求解容差。
    pub converged: bool,
    /// 非线性位置求解迭代次数。
    pub nonlinear_iterations: usize,
    /// 微分约束系统的数值秩。
    pub differential_rank: usize,
    /// 最大速度约束残差。
    pub velocity_residual: f64,
    /// 最大加速度约束残差。
    pub acceleration_residual: f64,
    /// 求解后的广义坐标状态。
    pub coordinates: Vec<GeneralizedCoordinate>,
    /// 求解后的组件位姿。
    pub component_poses: Vec<super::ComponentPose>,
    /// 各传动关系的最终残差。
    pub transmission_residuals: Vec<TransmissionResidual>,
    /// 未满足的运动副闭合残差。
    pub joint_closure_residuals: Vec<JointClosureResidual>,
    /// 约束秩、冲突和冗余诊断。
    pub constraint_report: super::MechanismConstraintReport,
    /// 当前处于活动状态的接触标识。
    pub active_contacts: Vec<String>,
    /// 求解过程中产生的稳定诊断。
    pub diagnostics: Vec<String>,
}

/// 机构学定义或求解错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MechanismError {
    /// 领域对象稳定标识重复。
    DuplicateId(String),
    /// 引用的广义坐标不存在。
    MissingCoordinate(String),
    /// 机构定义或数值参数非法。
    InvalidDefinition(String),
}

impl core::fmt::Display for MechanismError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "机构对象 ID 重复: {id}"),
            Self::MissingCoordinate(id) => write!(f, "广义坐标不存在: {id}"),
            Self::InvalidDefinition(message) => f.write_str(message),
        }
    }
}

/// 传动图位置、速度和加速度传播器。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MechanismSolver {
    /// 位置、速度和加速度求解容差。
    pub tolerance: f64,
    /// 非线性位置求解最大迭代次数。
    pub max_iterations: usize,
}

impl Default for MechanismSolver {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-9,
            max_iterations: 32,
        }
    }
}

impl MechanismSolver {
    /// 求值驱动、传动和运动学限位。动力载荷由后续动力求解器消费。
    pub fn evaluate(
        &self,
        system: &MechanismSystem,
        time: f64,
    ) -> Result<MechanismEvaluation, MechanismError> {
        if !self.tolerance.is_finite() || self.tolerance <= 0.0 {
            return Err(MechanismError::InvalidDefinition(
                "机构求解容差必须为正有限数".to_string(),
            ));
        }
        let mut coordinates = system.coordinates.clone();
        let mut indices = BTreeMap::new();
        for (index, coordinate) in coordinates.iter().enumerate() {
            if coordinate.id.trim().is_empty() {
                return Err(MechanismError::InvalidDefinition(
                    "广义坐标 ID 不能为空".to_string(),
                ));
            }
            if indices.insert(coordinate.id.clone(), index).is_some() {
                return Err(MechanismError::DuplicateId(coordinate.id.clone()));
            }
        }
        let mut driven = BTreeMap::new();
        for driver in system.drivers.iter().filter(|item| item.enabled) {
            let index = *indices
                .get(&driver.coordinate_id)
                .ok_or_else(|| MechanismError::MissingCoordinate(driver.coordinate_id.clone()))?;
            if driven
                .insert(driver.coordinate_id.clone(), driver.id.clone())
                .is_some()
            {
                return Err(MechanismError::InvalidDefinition(format!(
                    "坐标 {} 存在多个活动驱动",
                    driver.coordinate_id
                )));
            }
            let state = evaluate_motion_law(&driver.law, time).map_err(|message| {
                MechanismError::InvalidDefinition(format!("驱动 {}: {message}", driver.id))
            })?;
            assign(&mut coordinates[index], state);
        }
        for _ in 0..self.max_iterations.max(1) {
            let mut changed = false;
            for transmission in system.transmissions.iter().filter(|item| item.enabled) {
                for (id, state) in expected(&transmission.kind, &coordinates, &indices)? {
                    if driven.contains_key(&id) {
                        continue;
                    }
                    let index = *indices
                        .get(&id)
                        .ok_or_else(|| MechanismError::MissingCoordinate(id.clone()))?;
                    let previous = coordinates[index].position;
                    assign(&mut coordinates[index], state);
                    changed |= (previous - state.position).abs() > self.tolerance;
                }
            }
            if !changed {
                break;
            }
        }
        let unknown = coordinates
            .iter()
            .enumerate()
            .filter(|(_, value)| !driven.contains_key(&value.id))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let initial = unknown
            .iter()
            .map(|index| coordinates[*index].position)
            .collect::<Vec<_>>();
        let outcome = nonlinear::solve(
            &initial,
            self.tolerance,
            self.max_iterations,
            |candidate| {
                let mut sample = coordinates.clone();
                for (index, value) in unknown.iter().zip(candidate) {
                    sample[*index].position = *value;
                }
                equation_residuals(system, &sample, &indices, self.tolerance)
                    .map_err(|error| error.to_string())
            },
            |candidate, _| {
                equation_jacobian(
                    system,
                    &coordinates,
                    &indices,
                    self.tolerance,
                    &unknown,
                    candidate,
                )
            },
        )
        .map_err(MechanismError::InvalidDefinition)?;
        for (index, value) in unknown.iter().zip(&outcome.values) {
            coordinates[*index].position = *value;
        }
        let mut active_contacts = Vec::new();
        let mut blocked_coordinates = BTreeSet::new();
        for contact in system.contacts.iter().filter(|item| item.enabled) {
            match &contact.kind {
                ContactKind::JointLimit {
                    coordinate_id,
                    minimum,
                    maximum,
                    ..
                } => {
                    if minimum > maximum {
                        return Err(MechanismError::InvalidDefinition(format!(
                            "限位 {} 的最小值大于最大值",
                            contact.id
                        )));
                    }
                    let at = index(&indices, coordinate_id)?;
                    let old = coordinates[at].position;
                    coordinates[at].position = old.clamp(*minimum, *maximum);
                    if old != coordinates[at].position {
                        coordinates[at].velocity = 0.0;
                        coordinates[at].acceleration = 0.0;
                        blocked_coordinates.insert(coordinate_id.clone());
                        active_contacts.push(contact.id.clone());
                    }
                }
                ContactKind::UnilateralStop {
                    coordinate_id,
                    minimum_gap,
                } => {
                    let at = index(&indices, coordinate_id)?;
                    if coordinates[at].position < *minimum_gap {
                        coordinates[at].position = *minimum_gap;
                        coordinates[at].velocity = coordinates[at].velocity.max(0.0);
                        blocked_coordinates.insert(coordinate_id.clone());
                        active_contacts.push(contact.id.clone());
                    }
                }
                ContactKind::Backlash { first, second, .. }
                | ContactKind::Clutch {
                    input: first,
                    output: second,
                    ..
                } => {
                    index(&indices, first)?;
                    index(&indices, second)?;
                }
                ContactKind::Brake {
                    coordinate_id,
                    lock_position,
                    engaged,
                } => {
                    let at = index(&indices, coordinate_id)?;
                    if *engaged {
                        coordinates[at].position = *lock_position;
                        coordinates[at].velocity = 0.0;
                        coordinates[at].acceleration = 0.0;
                        blocked_coordinates.insert(coordinate_id.clone());
                        active_contacts.push(contact.id.clone());
                    }
                }
                ContactKind::CoulombFriction { coordinate_id, .. } => {
                    index(&indices, coordinate_id)?;
                }
            }
        }
        let velocities = coordinates.iter().map(|v| v.velocity).collect::<Vec<_>>();
        let accelerations = coordinates
            .iter()
            .map(|v| v.acceleration)
            .collect::<Vec<_>>();
        let fixed = coordinates
            .iter()
            .map(|v| driven.contains_key(&v.id) || blocked_coordinates.contains(&v.id))
            .collect::<Vec<_>>();
        let derivative_terms = constraint_manifold::differential_terms(
            system,
            &coordinates,
            self.tolerance,
            &velocities,
        )?;
        let differential = differential::solve(
            &velocities,
            &accelerations,
            &fixed,
            &derivative_terms.jacobian,
            &derivative_terms.curvature,
        )
        .map_err(MechanismError::InvalidDefinition)?;
        for (index, coordinate) in coordinates.iter_mut().enumerate() {
            coordinate.velocity = differential.velocities[index];
            coordinate.acceleration = differential.accelerations[index];
        }
        let mut residuals = Vec::new();
        let mut maximum = 0.0_f64;
        for transmission in system.transmissions.iter().filter(|item| item.enabled) {
            let residual = transmission_residual(&transmission.kind, &coordinates, &indices)?;
            maximum = maximum.max(residual.abs());
            residuals.push(TransmissionResidual {
                transmission_id: transmission.id.clone(),
                residual,
            });
        }
        let kinematics = kinematics::solve(
            &system.component_poses,
            &system.joints,
            &coordinates,
            self.tolerance,
        )
        .map_err(MechanismError::InvalidDefinition)?;
        let closure_residuals = kinematics
            .closures
            .into_iter()
            .map(|(joint_id, value)| JointClosureResidual {
                joint_id,
                translation_residual: (value[0] * value[0]
                    + value[1] * value[1]
                    + value[2] * value[2])
                    .sqrt(),
                rotation_residual: (value[3] * value[3]
                    + value[4] * value[4]
                    + value[5] * value[5])
                    .sqrt(),
            })
            .filter(|value| {
                value.translation_residual > self.tolerance
                    || value.rotation_residual > self.tolerance
            })
            .collect::<Vec<_>>();
        let closure_maximum = closure_residuals
            .iter()
            .map(|v| v.translation_residual.max(v.rotation_residual))
            .fold(0.0_f64, f64::max);
        let constraint_report =
            residual_report::analyze(system, &coordinates, time, self.tolerance)?;
        let mut diagnostics = kinematics.diagnostics;
        if !system.loads.is_empty() {
            diagnostics.push("当前结果为运动学采样，动力载荷尚未积分".to_string());
        }
        Ok(MechanismEvaluation {
            time,
            converged: outcome.converged
                && maximum
                    .max(closure_maximum)
                    .max(constraint_report.maximum_scaled_residual)
                    .max(differential.velocity_residual)
                    .max(differential.acceleration_residual)
                    <= self.tolerance,
            nonlinear_iterations: outcome.iterations,
            differential_rank: differential.rank,
            velocity_residual: differential.velocity_residual,
            acceleration_residual: differential.acceleration_residual,
            coordinates,
            component_poses: kinematics.poses,
            transmission_residuals: residuals,
            joint_closure_residuals: closure_residuals,
            constraint_report,
            active_contacts,
            diagnostics,
        })
    }
}

fn expected(
    kind: &TransmissionKind,
    values: &[GeneralizedCoordinate],
    indices: &BTreeMap<String, usize>,
) -> Result<Vec<(String, MotionState)>, MechanismError> {
    let state = |id: &str| -> Result<MotionState, MechanismError> {
        let value = &values[index(indices, id)?];
        Ok(MotionState {
            position: value.position,
            velocity: value.velocity,
            acceleration: value.acceleration,
        })
    };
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
            let a = state(input_angle)?;
            let sign = if matches!(mesh, GearMesh::External) {
                -1.0
            } else {
                1.0
            };
            vec![(
                output_angle.clone(),
                scale(
                    a,
                    sign * (*input_teeth as f64) / (*output_teeth as f64),
                    *phase,
                ),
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
            vec![(
                displacement.clone(),
                scale(state(angle)?, direction * pitch_radius, *offset),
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
            vec![(
                displacement.clone(),
                scale(state(angle)?, sign * lead / (2.0 * PI), *offset),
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
            vec![(
                driven_angle.clone(),
                scale(
                    state(driver_angle)?,
                    sign * driver_radius / driven_radius * (1.0 - slip_ratio),
                    *phase,
                ),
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
            vec![(
                driven_angle.clone(),
                scale(
                    state(driver_angle)?,
                    sign * (*driver_teeth as f64) / (*driven_teeth as f64),
                    *phase,
                ),
            )]
        }
        TransmissionKind::Universal {
            input_angle,
            output_angle,
            shaft_angle,
            phase,
        } => {
            let a = state(input_angle)?;
            let sine = a.position.sin();
            let cosine = a.position.cos();
            let shaft_sine = shaft_angle.sin();
            let shaft_cosine = shaft_angle.cos();
            let denominator = 1.0 - sine.powi(2) * shaft_sine.powi(2);
            let position = (sine * shaft_cosine).atan2(cosine) + phase;
            let ratio = shaft_cosine / denominator;
            // 万向节传动比随输入角变化，输出角加速度必须包含链式法则二阶项。
            let ratio_derivative =
                2.0 * shaft_cosine * sine * cosine * shaft_sine.powi(2)
                    / denominator.powi(2);
            vec![(
                output_angle.clone(),
                MotionState {
                    position,
                    velocity: ratio * a.velocity,
                    acceleration: ratio * a.acceleration
                        + ratio_derivative * a.velocity.powi(2),
                },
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
            let s = state(sun_angle)?;
            let r = state(ring_angle)?;
            let total = (*sun_teeth + *ring_teeth) as f64;
            vec![(
                carrier_angle.clone(),
                MotionState {
                    position: ((*sun_teeth as f64) * s.position
                        + (*ring_teeth as f64) * r.position)
                        / total
                        + *phase,
                    velocity: ((*sun_teeth as f64) * s.velocity
                        + (*ring_teeth as f64) * r.velocity)
                        / total,
                    acceleration: ((*sun_teeth as f64) * s.acceleration
                        + (*ring_teeth as f64) * r.acceleration)
                        / total,
                },
            )]
        }
        TransmissionKind::Differential {
            input_angle,
            left_output_angle,
            right_output_angle,
            final_drive_ratio,
            phase,
        } => {
            positive(final_drive_ratio.abs(), "差速器主减速比")?;
            let center = scale(state(input_angle)?, *final_drive_ratio, *phase);
            let left = state(left_output_angle)?;
            vec![(
                right_output_angle.clone(),
                MotionState {
                    position: 2.0 * center.position - left.position,
                    velocity: 2.0 * center.velocity - left.velocity,
                    acceleration: 2.0 * center.acceleration - left.acceleration,
                },
            )]
        }
        TransmissionKind::LinearCoupler {
            input,
            output,
            ratio,
            offset,
        } => vec![(output.clone(), scale(state(input)?, *ratio, *offset))],
        TransmissionKind::CamFollower {
            cam_angle,
            follower,
            profile,
            offset,
        } => {
            let a = state(cam_angle)?;
            let displacement = profile_value(profile, a.position)? + offset;
            let h = 1.0e-6;
            let first = (profile_value(profile, a.position + h)?
                - profile_value(profile, a.position - h)?)
                / (2.0 * h);
            let second = (profile_value(profile, a.position + h)?
                - 2.0 * profile_value(profile, a.position)?
                + profile_value(profile, a.position - h)?)
                / (h * h);
            vec![(
                follower.clone(),
                MotionState {
                    position: displacement,
                    velocity: first * a.velocity,
                    acceleration: second * a.velocity * a.velocity + first * a.acceleration,
                },
            )]
        }
    };
    Ok(output)
}

fn transmission_residual(
    kind: &TransmissionKind,
    values: &[GeneralizedCoordinate],
    indices: &BTreeMap<String, usize>,
) -> Result<f64, MechanismError> {
    let outputs = expected(kind, values, indices)?;
    let deadband = match kind {
        TransmissionKind::Gear { backlash, .. }
        | TransmissionKind::RackPinion { backlash, .. }
        | TransmissionKind::Screw { backlash, .. } => *backlash,
        TransmissionKind::Chain { slack, .. } => *slack,
        _ => 0.0,
    }
    .max(0.0);
    let mut result = 0.0_f64;
    for (id, target) in outputs {
        let error = values[index(indices, &id)?].position - target.position;
        result = result.max((error.abs() - deadband).max(0.0));
    }
    Ok(result)
}
fn equation_residuals(
    system: &MechanismSystem,
    values: &[GeneralizedCoordinate],
    _indices: &BTreeMap<String, usize>,
    tolerance: f64,
) -> Result<Vec<f64>, MechanismError> {
    constraint_manifold::position_residuals(system, values, tolerance)
}

fn equation_jacobian(
    system: &MechanismSystem,
    coordinates: &[GeneralizedCoordinate],
    _indices: &BTreeMap<String, usize>,
    tolerance: f64,
    unknown: &[usize],
    candidate: &[f64],
) -> Result<Vec<Vec<f64>>, String> {
    constraint_manifold::reduced_jacobian(system, coordinates, tolerance, unknown, candidate)
}
fn assign(target: &mut GeneralizedCoordinate, state: MotionState) {
    target.position = state.position;
    target.velocity = state.velocity;
    target.acceleration = state.acceleration;
}
fn scale(value: MotionState, ratio: f64, offset: f64) -> MotionState {
    MotionState {
        position: value.position * ratio + offset,
        velocity: value.velocity * ratio,
        acceleration: value.acceleration * ratio,
    }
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
        Err(MechanismError::InvalidDefinition(format!(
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
fn profile_value(profile: &CamProfile, angle: f64) -> Result<f64, MechanismError> {
    match profile {
        CamProfile::Harmonic {
            base,
            lift,
            start_angle,
            sweep_angle,
        } => {
            positive(sweep_angle.abs(), "凸轮行程角")?;
            let u = ((angle - start_angle) / sweep_angle).clamp(0.0, 1.0);
            Ok(base + 0.5 * lift * (1.0 - (PI * u).cos()))
        }
        CamProfile::Table { samples, periodic } => profile_table(samples, *periodic, angle),
    }
}
fn profile_table(
    samples: &[ProfilePoint],
    periodic: bool,
    angle: f64,
) -> Result<f64, MechanismError> {
    if samples.is_empty() {
        return Err(MechanismError::InvalidDefinition(
            "凸轮轮廓表不能为空".to_string(),
        ));
    }
    if samples.windows(2).any(|v| v[0].angle >= v[1].angle) {
        return Err(MechanismError::InvalidDefinition(
            "凸轮轮廓角度必须严格递增".to_string(),
        ));
    }
    if samples.len() == 1 {
        return Ok(samples[0].displacement);
    }
    let first = samples[0];
    let last = samples[samples.len() - 1];
    let a = if periodic {
        first.angle + (angle - first.angle).rem_euclid(last.angle - first.angle)
    } else {
        angle.clamp(first.angle, last.angle)
    };
    let at = samples
        .windows(2)
        .position(|v| a >= v[0].angle && a <= v[1].angle)
        .unwrap_or(samples.len() - 2);
    let left = samples[at];
    let right = samples[at + 1];
    let u = (a - left.angle) / (right.angle - left.angle);
    Ok(left.displacement + (right.displacement - left.displacement) * u)
}
