//! 扁平草图状态上的可微解析几何原语。
use core::ops::{Add, Mul, Sub};
use rcmg_core::XYZ;

use alloc::vec::Vec;
use rcmg_calculus::DifferentiableScalar;

use super::super::ConstraintError;
use crate::constraints::types::{EntityId, GeometricEntity};

pub(super) struct EntityState<'a, S> {
    entities: &'a [GeometricEntity],
    state: &'a [S],
    offsets: Vec<usize>,
}

impl<'a, S: DifferentiableScalar> EntityState<'a, S> {
    pub fn new(entities: &'a [GeometricEntity], state: &'a [S]) -> Result<Self, ConstraintError> {
        let mut offsets = Vec::with_capacity(entities.len());
        let mut offset = 0;
        for entity in entities {
            offsets.push(offset);
            offset += entity.dof_count();
        }
        if offset != state.len() {
            return Err(ConstraintError::InvalidInput("解析约束状态维数不匹配"));
        }
        Ok(Self {
            entities,
            state,
            offsets,
        })
    }

    pub fn point(&self, id: EntityId) -> Result<XYZ<S>, ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Point(_)
            | GeometricEntity::Circle { .. }
            | GeometricEntity::Arc { .. } => Ok(self.xyz(offset)),
            GeometricEntity::Line { .. } => Ok(self
                .xyz(offset)
                .add(self.xyz(offset + 3))
                .mul(S::constant(0.5))),
            GeometricEntity::Curve(_) | GeometricEntity::Parameter(_) => {
                Err(ConstraintError::InvalidConstraint("实体不是解析点"))
            }
        }
    }

    pub fn line(&self, id: EntityId) -> Result<(XYZ<S>, XYZ<S>), ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Line { .. } => Ok((self.xyz(offset), self.xyz(offset + 3))),
            _ => Err(ConstraintError::InvalidConstraint("实体不是线段")),
        }
    }

    pub fn circle(&self, id: EntityId) -> Result<(XYZ<S>, S), ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. } => {
                Ok((self.xyz(offset), self.state[offset + 3].clone()))
            }
            _ => Err(ConstraintError::InvalidConstraint("实体不是圆或圆弧")),
        }
    }

    pub fn arc(&self, id: EntityId) -> Result<(S, S, S), ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Arc { .. } => Ok((
                self.state[offset + 3].clone(),
                self.state[offset + 4].clone(),
                self.state[offset + 5].clone(),
            )),
            _ => Err(ConstraintError::InvalidConstraint("实体不是圆弧")),
        }
    }

    pub fn entity(&self, id: EntityId) -> Result<&GeometricEntity, ConstraintError> {
        self.entities
            .get(id.0)
            .ok_or(ConstraintError::InvalidEntity(id))
    }

    pub fn entity_offset(&self, id: EntityId) -> Result<usize, ConstraintError> {
        self.offset(id)
    }

    pub fn value(&self, offset: usize) -> Result<S, ConstraintError> {
        self.state
            .get(offset)
            .cloned()
            .ok_or(ConstraintError::InvalidInput("曲线状态索引越界"))
    }

    pub fn vector_at(&self, offset: usize) -> Result<XYZ<S>, ConstraintError> {
        if offset + 2 >= self.state.len() {
            return Err(ConstraintError::InvalidInput("曲线向量状态索引越界"));
        }
        Ok(self.xyz(offset))
    }

    pub fn parameter(&self, id: EntityId) -> Result<S, ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Parameter(parameter) => {
                let value = self.state[offset].clone();
                let numeric = if parameter.periodic {
                    parameter.minimum
                        + (value.value() as f32 - parameter.minimum)
                            .rem_euclid(parameter.maximum - parameter.minimum)
                } else {
                    (value.value() as f32).clamp(parameter.minimum, parameter.maximum)
                } as f64;
                let original = value.value();
                Ok(if numeric == original {
                    value
                } else {
                    value + S::constant(numeric - original)
                })
            }
            _ => Err(ConstraintError::InvalidConstraint("实体不是曲线参数")),
        }
    }

    fn offset(&self, id: EntityId) -> Result<usize, ConstraintError> {
        self.offsets
            .get(id.0)
            .copied()
            .ok_or(ConstraintError::InvalidEntity(id))
    }

    fn xyz(&self, offset: usize) -> XYZ<S> {
        XYZ {
            x: self.state[offset].clone(),
            y: self.state[offset + 1].clone(),
            z: self.state[offset + 2].clone(),
        }
    }
}

pub(super) fn normalize<S: DifferentiableScalar>(value: XYZ<S>) -> XYZ<S> {
    let length = value.clone().length_squared().sqrt();
    if length.value() <= 1.0e-8 {
        XYZ::new(S::constant(1.0), S::constant(0.0), S::constant(0.0))
    } else {
        value.mul(S::constant(1.0) / length)
    }
}

pub(super) fn distance<S: DifferentiableScalar>(left: XYZ<S>, right: XYZ<S>) -> S {
    left.sub(right).length_squared().sqrt()
}

pub(super) fn direction_angle<S: DifferentiableScalar>(left: XYZ<S>, right: XYZ<S>) -> S {
    let left = normalize(left);
    let right = normalize(right);
    left.clone()
        .cross(right.clone())
        .length_squared()
        .sqrt()
        .atan2(left.dot(right))
}

pub(super) fn branch_angle<S: DifferentiableScalar>(
    left: XYZ<S>,
    right: XYZ<S>,
    normal: XYZ<S>,
    branch: crate::constraints::AngleBranch,
) -> S {
    use crate::constraints::AngleBranch;
    let minor = direction_angle(left.clone(), right.clone());
    match branch {
        AngleBranch::Minor => minor,
        AngleBranch::Reflex => S::constant(core::f64::consts::TAU) - minor,
        AngleBranch::CounterClockwise => oriented_angle(left, right, normal),
        AngleBranch::Clockwise => oriented_angle(right, left, normal),
    }
}

fn oriented_angle<S: DifferentiableScalar>(left: XYZ<S>, right: XYZ<S>, normal: XYZ<S>) -> S {
    let left = normalize(left);
    let right = normalize(right);
    let normal = normalize(normal);
    let mut angle = normal
        .dot(left.clone().cross(right.clone()))
        .atan2(left.dot(right));
    if angle.value() < 0.0 {
        angle = angle + S::constant(core::f64::consts::TAU);
    }
    angle
}

pub(super) fn point_line_distance<S: DifferentiableScalar>(
    point: XYZ<S>,
    start: XYZ<S>,
    end: XYZ<S>,
) -> S {
    let direction = end.sub(start.clone());
    let length = direction.clone().length_squared().sqrt();
    if length.value() <= 1.0e-8 {
        point.sub(start).length_squared().sqrt()
    } else {
        point.sub(start).cross(direction).length_squared().sqrt() / length
    }
}

pub(super) fn reflect<S: DifferentiableScalar>(
    point: XYZ<S>,
    start: XYZ<S>,
    end: XYZ<S>,
) -> XYZ<S> {
    let axis = end.sub(start.clone());
    let denominator = axis.clone().length_squared();
    if denominator.value() <= 1.0e-8 {
        return start.mul(S::constant(2.0)).sub(point);
    }
    let factor = point.clone().sub(start.clone()).dot(axis.clone()) / denominator;
    start.add(axis.mul(factor)).mul(S::constant(2.0)).sub(point)
}
