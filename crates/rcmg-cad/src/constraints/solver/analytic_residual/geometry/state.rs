//! 同一求值批次的原实体/变量快照与最小数据访问；不是可发布的第二作者。
use crate::constraints::solver::ConstraintError;
use crate::constraints::types::{EntityId, GeometricEntity};
use alloc::vec::Vec;
use core::ops::{Add, Mul};
use rcmg_core::XYZ;
use rcmg_curve::{ParametricCurve, nurbs::FrozenNurbsView};
use rcmg_traits::DifferentiableScalar;
mod construction;

pub(in crate::constraints::solver::analytic_residual) struct EntityState<'a, S> {
    entities: &'a [GeometricEntity],
    state: &'a [S],
    offsets: Vec<usize>,
    shapes: &'a [crate::constraints::types::Shape],
    // 原变量批次的派生快照；NURBS只持借用系数，不复制其完整控制网。
    curves: Vec<Option<ParametricCurve<S>>>,
    nurbs: Vec<Option<FrozenNurbsView<'a, f32>>>,
}

impl<'a, S: DifferentiableScalar> EntityState<'a, S> {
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

    pub fn vector_at(&self, offset: usize) -> Result<XYZ<S>, ConstraintError> {
        if offset + 2 >= self.state.len() {
            return Err(ConstraintError::InvalidInput("曲线向量状态索引越界"));
        }
        Ok(self.xyz(offset))
    }

    pub fn normal(&self, id: EntityId) -> Result<XYZ<S>, ConstraintError> {
        let e = self.entity(id)?;
        if self.shapes[id.0].axis {
            return self.vector_at(self.offset(id)? + e.dof_count());
        }
        let n = crate::constraints::types::normal(e)
            .ok_or(ConstraintError::InvalidConstraint("期望带法向的圆或圆弧"))?;
        let d = n.length();
        let f = |v: f32| S::constant(f64::from(v / d));
        Ok(XYZ::new(f(n.x), f(n.y), f(n.z)))
    }

    pub fn weight(&self, id: EntityId, index: usize) -> Result<S, ConstraintError> {
        use crate::constraints::types::weight;
        if let Some(Some(c)) = self.curves.get(id.0) {
            if let Some(w) = weight(c, index) {
                return Ok(w.clone());
            }
        } else if let GeometricEntity::Curve(source) = self.entity(id)?
            && let Some(w) = weight(source, index)
        {
            return Ok(S::constant(f64::from(*w)));
        }
        Err(ConstraintError::InvalidConstraint("权重下标无效"))
    }
    /// 权重越界试探步保留原值，边界残差提供返回区间的梯度。
    pub fn raw_parameter(&self, id: EntityId) -> Result<S, ConstraintError> {
        Ok(self.state[self.offset(id)?].clone())
    }

    pub fn parameter(&self, id: EntityId) -> Result<S, ConstraintError> {
        let offset = self.offset(id)?;
        match self.entity(id)? {
            GeometricEntity::Parameter(parameter) => {
                let value = self.state[offset].clone();
                let lower = S::constant(f64::from(parameter.minimum));
                let upper = S::constant(f64::from(parameter.maximum));
                Ok(if parameter.periodic {
                    lower.clone() + (value - lower.clone()).rem_euclid(upper - lower)
                } else if value.value() < lower.value() {
                    lower
                } else if value.value() > upper.value() {
                    upper
                } else {
                    value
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
