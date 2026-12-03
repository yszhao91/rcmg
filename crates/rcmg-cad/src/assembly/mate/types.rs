//! 标准、高级与机械配合的统一总和类型。

use super::{AdvancedMate, MateEntity, MechanicalMate, StandardMate};

/// 配合语义总和类型。
#[derive(Debug, Clone)]
pub enum MateType {
    /// 标准几何配合。
    Standard(StandardMate),
    /// 高级几何或范围配合。
    Advanced(AdvancedMate),
    /// 机构与传动配合。
    Mechanical(MechanicalMate),
}

impl MateType {
    /// 返回该配合消除的相对自由度数量。
    pub fn constrained_dof(&self) -> usize {
        match self {
            Self::Standard(value) => value.constrained_dof(),
            Self::Advanced(value) => value.constrained_dof(),
            Self::Mechanical(value) => value.constrained_dof(),
        }
    }

    /// 验证选择实体数量是否满足具体语义。
    pub fn validate_entities(&self, entities: &[MateEntity]) -> bool {
        match self {
            Self::Standard(value) => value.accepts_entity_count(entities.len()),
            Self::Advanced(value) => value.accepts_entity_count(entities.len()),
            Self::Mechanical(value) => value.accepts_entity_count(entities.len()),
        }
    }
}
