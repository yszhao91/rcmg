//! 不进入持久约束图的交互求解目标与命中诊断。

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::model::ConstraintError;
use crate::constraints::types::{EntityId, GeometricEntity};

/// 一次求解请求中的瞬态几何目标。
///
/// 目标只用于在正式约束允许的自由度中选择连续构型，不改变约束秩、冲突集合或文档。
#[derive(Debug, Clone, PartialEq)]
pub enum TransientSolveGoal {
    /// 将点实体引导到绝对位置；`weight` 只表达同级目标之间的相对强度。
    PointPosition {
        /// 被引导的点实体。
        point: EntityId,
        /// 目标绝对位置。
        target: XYZ<f32>,
        /// 同一次求解中该目标的相对权重。
        weight: f32,
    },
}

impl TransientSolveGoal {
    /// 创建单位相对权重的点位置目标。
    pub const fn point_position(point: EntityId, target: XYZ<f32>) -> Self {
        Self::PointPosition {
            point,
            target,
            weight: 1.0,
        }
    }

    pub(crate) const fn entity_id(&self) -> EntityId {
        match self {
            Self::PointPosition { point, .. } => *point,
        }
    }

    pub(crate) fn remap(&self, mapping: &[Option<EntityId>]) -> Option<Self> {
        match self {
            Self::PointPosition {
                point,
                target,
                weight,
            } => Some(Self::PointPosition {
                point: mapping.get(point.0).copied().flatten()?,
                target: *target,
                weight: *weight,
            }),
        }
    }
}

/// 一个瞬态目标在硬约束求解后的实际几何误差。
#[derive(Debug, Clone, PartialEq)]
pub struct TransientGoalResidual {
    /// 输入目标数组中的稳定序号。
    pub goal_index: usize,
    /// 目标引用的全局实体。
    pub entity_id: EntityId,
    /// 求解后实体与目标之间的欧氏距离。
    pub residual: f32,
}

pub(crate) fn validate_transient_goals(
    goals: &[TransientSolveGoal],
    entities: &[GeometricEntity],
) -> Result<(), ConstraintError> {
    for (index, goal) in goals.iter().enumerate() {
        let id = goal.entity_id();
        let entity = entities.get(id.0).ok_or(ConstraintError::InvalidEntity(id))?;
        if goals[..index]
            .iter()
            .any(|existing| existing.entity_id() == id)
        {
            return Err(ConstraintError::InvalidInput("同一实体存在重复瞬态目标"));
        }
        match goal {
            TransientSolveGoal::PointPosition { target, weight, .. } => {
                if !matches!(entity, GeometricEntity::Point(_)) {
                    return Err(ConstraintError::InvalidConstraint(
                        "瞬态点位置目标要求点实体",
                    ));
                }
                if !target.x.is_finite()
                    || !target.y.is_finite()
                    || !target.z.is_finite()
                    || !weight.is_finite()
                    || *weight <= 0.0
                {
                    return Err(ConstraintError::InvalidInput("瞬态目标参数无效"));
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn transient_goal_residuals(
    goals: &[TransientSolveGoal],
    entities: &[GeometricEntity],
) -> Result<Vec<TransientGoalResidual>, ConstraintError> {
    goals
        .iter()
        .enumerate()
        .map(|(goal_index, goal)| {
            let id = goal.entity_id();
            let entity = entities.get(id.0).ok_or(ConstraintError::InvalidEntity(id))?;
            let residual = match (goal, entity) {
                (TransientSolveGoal::PointPosition { target, .. }, GeometricEntity::Point(point)) => {
                    (*point - *target).length()
                }
                _ => {
                    return Err(ConstraintError::InvalidConstraint(
                        "瞬态目标与实体类型不兼容",
                    ));
                }
            };
            Ok(TransientGoalResidual {
                goal_index,
                entity_id: id,
                residual,
            })
        })
        .collect()
}
