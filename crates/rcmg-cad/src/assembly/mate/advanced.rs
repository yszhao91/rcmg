//! 高级几何、路径和范围配合。

use alloc::vec::Vec;
use super::{LimitType, MateConstraint, MateEntity, MateType};

/// 高级配合类型。
#[derive(Debug, Clone)]
pub enum AdvancedMate {
    /// 关于参考平面对称。
    Symmetric,
    /// 槽宽居中。
    Width {
        /// 是否启用槽宽中心定位。
        centering: bool,
    },
    /// 点沿路径运动。
    Path {
        /// 沿路径的目标距离。
        distance: f32,
        /// 沿路径推进时的螺旋节距。
        pitch: f32,
    },
    /// 两个位移按比例耦合。
    LinearCoupler {
        /// 第二位移相对第一位移的耦合比。
        ratio: f32,
    },
    /// 距离或角度范围限制。
    Limit {
        /// 范围限制的物理类型。
        limit_type: LimitType,
        /// 允许的最小值。
        minimum: f32,
        /// 允许的最大值。
        maximum: f32,
    },
    /// 两个轮廓中心对齐。
    ProfileCenter,
    /// 多轮皮带或链条传动。
    BeltChain {
        /// 皮带或链条的目标总长度。
        belt_length: f32,
    },
    /// 凸轮轮廓与从动件接触。
    CamFollower,
}

impl AdvancedMate {
    pub(super) fn constrained_dof(&self) -> usize {
        match self {
            Self::Symmetric => 3,
            Self::Width { .. } => 3,
            Self::ProfileCenter => 2,
            Self::Path { .. } => 5,
            Self::LinearCoupler { .. } | Self::BeltChain { .. } | Self::CamFollower => 1,
            Self::Limit { .. } => 0,
        }
    }

    pub(super) fn accepts_entity_count(&self, count: usize) -> bool {
        match self {
            Self::Symmetric | Self::Width { .. } => count == 3,
            Self::BeltChain { .. } => count >= 2,
            _ => count == 2,
        }
    }
}

impl MateConstraint {
    /// 创建关于参考平面的对称配合。
    pub fn new_symmetric(first: MateEntity, second: MateEntity, plane: MateEntity) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::Symmetric), alloc::vec![first, second, plane])
    }

    /// 创建槽宽居中配合。
    pub fn new_width(tab: MateEntity, first_slot: MateEntity, second_slot: MateEntity,
        centering: bool) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::Width { centering }),
            alloc::vec![tab, first_slot, second_slot])
    }

    /// 创建点沿路径配合。
    pub fn new_path(point: MateEntity, path: MateEntity, distance: f32) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::Path { distance, pitch: 0.0 }),
            alloc::vec![point, path])
    }

    /// 创建线性位移耦合。
    pub fn new_linear_coupler(first: MateEntity, second: MateEntity, ratio: f32) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::LinearCoupler { ratio }), alloc::vec![first, second])
    }

    /// 创建距离范围限制。
    pub fn new_limit_distance(first: MateEntity, second: MateEntity, minimum: f32, maximum: f32) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::Limit {
            limit_type: LimitType::Distance, minimum, maximum,
        }), alloc::vec![first, second])
    }

    /// 创建角度范围限制。
    pub fn new_limit_angle(first: MateEntity, second: MateEntity, minimum: f32, maximum: f32) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::Limit {
            limit_type: LimitType::Angle, minimum, maximum,
        }), alloc::vec![first, second])
    }

    /// 创建轮廓中心配合。
    pub fn new_profile_center(first: MateEntity, second: MateEntity) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::ProfileCenter), alloc::vec![first, second])
    }

    /// 创建支持多轮系实体的皮带或链条配合。
    pub fn new_belt_chain(entities: Vec<MateEntity>, belt_length: f32) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::BeltChain { belt_length }), entities)
    }

    /// 创建凸轮从动件高级配合。
    pub fn new_cam_follower(cam: MateEntity, follower: MateEntity) -> Self {
        Self::new(MateType::Advanced(AdvancedMate::CamFollower), alloc::vec![cam, follower])
    }
}
