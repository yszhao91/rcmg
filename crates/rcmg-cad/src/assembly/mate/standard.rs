//! 标准几何配合。

use super::{Alignment, MateConstraint, MateEntity, MateType, TangentContactMode};

/// 标准配合类型。
#[derive(Debug, Clone)]
pub enum StandardMate {
    /// 重合配合。
    Coincident {
        /// 两个参考方向的对齐方式。
        alignment: Alignment,
    },
    /// 同轴配合。
    Concentric {
        /// 两条轴线的对齐方式。
        alignment: Alignment,
    },
    /// 固定距离配合。
    Distance {
        /// 目标距离。
        distance: f32,
        /// 参考方向的对齐方式。
        alignment: Alignment,
        /// 是否反转标注方向。
        flip_dimension: bool,
    },
    /// 平行配合。
    Parallel {
        /// 两个方向的对齐方式。
        alignment: Alignment,
    },
    /// 垂直配合。
    Perpendicular,
    /// 相切配合。
    Tangent {
        /// 接触法向的对齐方式。
        alignment: Alignment,
        /// 内切或外切接触拓扑。
        contact_mode: TangentContactMode,
    },
    /// 固定角度配合。
    Angle {
        /// 目标夹角。
        angle: f32,
        /// 两个参考方向的对齐方式。
        alignment: Alignment,
        /// 是否反转角度标注方向。
        flip_dimension: bool,
    },
    /// 锁定相对位姿。
    Lock,
    /// 固定组件位姿。
    Fixed,
    /// 圆形实体同心同轴配合。
    CoaxialConcentric {
        /// 圆形实体轴线的对齐方式。
        alignment: Alignment,
    },
}

impl StandardMate {
    pub(super) fn constrained_dof(&self) -> usize {
        match self {
            Self::Coincident { .. } => 3,
            Self::Concentric { .. } => 4,
            Self::Distance { .. } => 3,
            Self::Parallel { .. } => 2,
            Self::Perpendicular | Self::Tangent { .. } | Self::Angle { .. } => 1,
            Self::Lock | Self::Fixed => 6,
            Self::CoaxialConcentric { .. } => 4,
        }
    }

    pub(super) fn accepts_entity_count(&self, count: usize) -> bool { count == 2 }
}

impl MateConstraint {
    /// 创建重合配合。
    pub fn new_coincident(first: MateEntity, second: MateEntity, alignment: Alignment) -> Self {
        Self::new(MateType::Standard(StandardMate::Coincident { alignment }), alloc::vec![first, second])
    }

    /// 创建同轴配合。
    pub fn new_concentric(first: MateEntity, second: MateEntity, alignment: Alignment) -> Self {
        Self::new(MateType::Standard(StandardMate::Concentric { alignment }), alloc::vec![first, second])
    }

    /// 创建固定距离配合。
    pub fn new_distance(first: MateEntity, second: MateEntity, distance: f32, alignment: Alignment) -> Self {
        Self::new(MateType::Standard(StandardMate::Distance {
            distance, alignment, flip_dimension: false,
        }), alloc::vec![first, second])
    }

    /// 创建平行配合。
    pub fn new_parallel(first: MateEntity, second: MateEntity, alignment: Alignment) -> Self {
        Self::new(MateType::Standard(StandardMate::Parallel { alignment }), alloc::vec![first, second])
    }

    /// 创建垂直配合。
    pub fn new_perpendicular(first: MateEntity, second: MateEntity) -> Self {
        Self::new(MateType::Standard(StandardMate::Perpendicular), alloc::vec![first, second])
    }

    /// 创建相切配合。
    pub fn new_tangent(first: MateEntity, second: MateEntity, alignment: Alignment) -> Self {
        Self::new_tangent_with_contact(
            first,
            second,
            alignment,
            TangentContactMode::External,
        )
    }

    /// 创建带有显式内切或外切拓扑的相切配合。
    pub fn new_tangent_with_contact(
        first: MateEntity,
        second: MateEntity,
        alignment: Alignment,
        contact_mode: TangentContactMode,
    ) -> Self {
        Self::new(
            MateType::Standard(StandardMate::Tangent { alignment, contact_mode }),
            alloc::vec![first, second],
        )
    }

    /// 创建固定角度配合。
    pub fn new_angle(first: MateEntity, second: MateEntity, angle: f32, alignment: Alignment) -> Self {
        Self::new(MateType::Standard(StandardMate::Angle {
            angle, alignment, flip_dimension: false,
        }), alloc::vec![first, second])
    }

    /// 创建相对锁定配合。
    pub fn new_lock(first: MateEntity, second: MateEntity) -> Self {
        Self::new(MateType::Standard(StandardMate::Lock), alloc::vec![first, second])
    }

    /// 创建完全固定配合。
    pub fn new_fixed(first: MateEntity, second: MateEntity) -> Self {
        Self::new(MateType::Standard(StandardMate::Fixed), alloc::vec![first, second])
    }

    /// 创建同心同轴配合。
    pub fn new_coaxial_concentric(first: MateEntity, second: MateEntity, alignment: Alignment) -> Self {
        Self::new(MateType::Standard(StandardMate::CoaxialConcentric { alignment }), alloc::vec![first, second])
    }
}
