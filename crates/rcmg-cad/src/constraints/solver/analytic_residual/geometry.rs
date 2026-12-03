//! 扁平草图状态上的可微解析几何原语。

use alloc::vec::Vec;
use rcmg_calculus::DifferentiableScalar;

use crate::constraints::types::{EntityId, GeometricEntity};
use super::super::ConstraintError;

#[derive(Debug, Clone)]
pub(super) struct Vector3<S> { pub x: S, pub y: S, pub z: S }

impl<S: DifferentiableScalar> Vector3<S> {
    pub fn constant(x: f64, y: f64, z: f64) -> Self { Self { x: S::constant(x), y: S::constant(y), z: S::constant(z) } }
    pub fn add(self, right: Self) -> Self { Self { x: self.x+right.x, y: self.y+right.y, z: self.z+right.z } }
    pub fn sub(self, right: Self) -> Self { Self { x: self.x-right.x, y: self.y-right.y, z: self.z-right.z } }
    pub fn scale(self, value: S) -> Self { Self { x:self.x*value.clone(), y:self.y*value.clone(), z:self.z*value } }
    pub fn dot(&self, right: &Self) -> S { self.x.clone()*right.x.clone()+self.y.clone()*right.y.clone()+self.z.clone()*right.z.clone() }
    pub fn cross(&self, right: &Self) -> Self { Self { x:self.y.clone()*right.z.clone()-self.z.clone()*right.y.clone(), y:self.z.clone()*right.x.clone()-self.x.clone()*right.z.clone(), z:self.x.clone()*right.y.clone()-self.y.clone()*right.x.clone() } }
    pub fn length(&self) -> S { self.dot(self).sqrt() }
    pub fn values(self) -> Vec<S> { alloc::vec![self.x, self.y, self.z] }
}

pub(super) struct EntityState<'a, S> {
    entities: &'a [GeometricEntity],
    state: &'a [S],
    offsets: Vec<usize>,
}

impl<'a, S: DifferentiableScalar> EntityState<'a, S> {
    pub fn new(entities: &'a [GeometricEntity], state: &'a [S]) -> Result<Self, ConstraintError> {
        let mut offsets = Vec::with_capacity(entities.len());
        let mut offset = 0;
        for entity in entities { offsets.push(offset); offset += entity.dof_count(); }
        if offset != state.len() { return Err(ConstraintError::InvalidInput("解析约束状态维数不匹配")); }
        Ok(Self { entities, state, offsets })
    }

    pub fn point(&self, id: EntityId) -> Result<Vector3<S>, ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Point(_) | GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. } => Ok(self.xyz(offset)),
            GeometricEntity::Line { .. } => Ok(self.xyz(offset).add(self.xyz(offset+3)).scale(S::constant(0.5))),
            GeometricEntity::Curve(_) | GeometricEntity::Parameter(_) => Err(ConstraintError::InvalidConstraint("实体不是解析点")),
        }
    }

    pub fn line(&self, id: EntityId) -> Result<(Vector3<S>, Vector3<S>), ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Line { .. } => Ok((self.xyz(offset), self.xyz(offset+3))),
            _ => Err(ConstraintError::InvalidConstraint("实体不是线段")),
        }
    }

    pub fn circle(&self, id: EntityId) -> Result<(Vector3<S>, S), ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. } => Ok((self.xyz(offset), self.state[offset+3].clone())),
            _ => Err(ConstraintError::InvalidConstraint("实体不是圆或圆弧")),
        }
    }

    pub fn arc(&self, id: EntityId) -> Result<(S, S, S), ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Arc { .. } => Ok((self.state[offset+3].clone(), self.state[offset+4].clone(), self.state[offset+5].clone())),
            _ => Err(ConstraintError::InvalidConstraint("实体不是圆弧")),
        }
    }

    pub fn entity(&self, id: EntityId) -> Result<&GeometricEntity, ConstraintError> {
        self.entities.get(id.0).ok_or(ConstraintError::InvalidEntity(id))
    }

    pub fn entity_offset(&self, id: EntityId) -> Result<usize, ConstraintError> { self.offset(id) }

    pub fn value(&self, offset: usize) -> Result<S, ConstraintError> {
        self.state.get(offset).cloned().ok_or(ConstraintError::InvalidInput("曲线状态索引越界"))
    }

    pub fn vector_at(&self, offset: usize) -> Result<Vector3<S>, ConstraintError> {
        if offset + 2 >= self.state.len() { return Err(ConstraintError::InvalidInput("曲线向量状态索引越界")); }
        Ok(self.xyz(offset))
    }

    pub fn parameter(&self, id: EntityId) -> Result<S, ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Parameter(parameter) => {
                let value = self.state[offset].clone();
                let numeric = if parameter.periodic {
                    parameter.minimum + (value.value() as f32 - parameter.minimum)
                        .rem_euclid(parameter.maximum - parameter.minimum)
                } else {
                    (value.value() as f32).clamp(parameter.minimum, parameter.maximum)
                } as f64;
                let original = value.value();
                Ok(if numeric == original { value } else { value + S::constant(numeric - original) })
            }
            _ => Err(ConstraintError::InvalidConstraint("实体不是曲线参数")),
        }
    }

    fn offset(&self, id: EntityId) -> Result<usize, ConstraintError> {
        self.offsets.get(id.0).copied().ok_or(ConstraintError::InvalidEntity(id))
    }

    fn xyz(&self, offset: usize) -> Vector3<S> {
        Vector3 { x:self.state[offset].clone(), y:self.state[offset+1].clone(), z:self.state[offset+2].clone() }
    }
}

pub(super) fn normalize<S: DifferentiableScalar>(value: Vector3<S>) -> Vector3<S> {
    let length = value.length();
    if length.value() <= 1.0e-8 { Vector3::constant(1.0,0.0,0.0) } else { value.scale(S::constant(1.0)/length) }
}

pub(super) fn distance<S: DifferentiableScalar>(left: Vector3<S>, right: Vector3<S>) -> S { left.sub(right).length() }

pub(super) fn direction_angle<S: DifferentiableScalar>(left: Vector3<S>, right: Vector3<S>) -> S {
    let left = normalize(left); let right = normalize(right);
    left.cross(&right).length().atan2(left.dot(&right))
}

pub(super) fn branch_angle<S: DifferentiableScalar>(
    left: Vector3<S>, right: Vector3<S>, normal: Vector3<S>,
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

fn oriented_angle<S: DifferentiableScalar>(left: Vector3<S>, right: Vector3<S>, normal: Vector3<S>) -> S {
    let left = normalize(left); let right = normalize(right); let normal = normalize(normal);
    let mut angle = normal.dot(&left.cross(&right)).atan2(left.dot(&right));
    if angle.value() < 0.0 { angle = angle + S::constant(core::f64::consts::TAU); }
    angle
}

pub(super) fn point_line_distance<S: DifferentiableScalar>(point: Vector3<S>, start: Vector3<S>, end: Vector3<S>) -> S {
    let direction = end.sub(start.clone());
    let length = direction.length();
    if length.value() <= 1.0e-8 { point.sub(start).length() } else { point.sub(start).cross(&direction).length()/length }
}

pub(super) fn reflect<S: DifferentiableScalar>(point: Vector3<S>, start: Vector3<S>, end: Vector3<S>) -> Vector3<S> {
    let axis = end.sub(start.clone());
    let denominator = axis.dot(&axis);
    if denominator.value() <= 1.0e-8 { return start.scale(S::constant(2.0)).sub(point); }
    let factor = point.clone().sub(start.clone()).dot(&axis)/denominator;
    start.add(axis.scale(factor)).scale(S::constant(2.0)).sub(point)
}
