//! 机构与传动配合。

use super::{CamType, MateConstraint, MateEntity, MateType};

/// 机械配合类型。
#[derive(Debug, Clone)]
pub enum MechanicalMate {
    /// 齿轮传动。
    Gear {
        /// 从动角相对主动角的传动比。
        ratio: f32,
        /// 是否反转传动方向。
        reverse: bool,
    },
    /// 凸轮传动。
    Cam {
        /// 凸轮运动规律类型。
        cam_type: CamType,
    },
    /// 单旋转自由度铰链。
    Hinge {
        /// 可选的最小和最大转角。
        angle_limits: Option<(f32, f32)>,
    },
    /// 单平移自由度滑块。
    Slider {
        /// 可选的最小和最大位移。
        distance_limits: Option<(f32, f32)>,
    },
    /// 旋转和平移耦合的螺旋副。
    Screw {
        /// 每转对应的轴向位移。
        pitch: f32,
        /// 是否采用右旋螺纹方向。
        right_handed: bool,
    },
    /// 双旋转自由度万向节。
    UniversalJoint,
    /// 齿条齿轮传动。
    RackPinion {
        /// 小齿轮节圆直径。
        pitch_diameter: f32,
        /// 是否反转位移方向。
        reverse: bool,
    },
}

impl MechanicalMate {
    pub(super) fn constrained_dof(&self) -> usize {
        match self {
            Self::Gear { .. } | Self::Cam { .. } | Self::RackPinion { .. } => 1,
            Self::Hinge { .. } | Self::Slider { .. } | Self::Screw { .. } => 5,
            Self::UniversalJoint => 4,
        }
    }

    pub(super) fn accepts_entity_count(&self, count: usize) -> bool {
        match self {
            Self::Gear { .. } | Self::Cam { .. } | Self::RackPinion { .. } => count == 2,
            Self::Hinge { .. } | Self::Slider { .. } | Self::Screw { .. } => count == 3,
            Self::UniversalJoint => count == 4,
        }
    }
}

impl MateConstraint {
    /// 创建齿轮传动配合。
    pub fn new_gear(first_axis: MateEntity, second_axis: MateEntity, ratio: f32, reverse: bool) -> Self {
        Self::new(MateType::Mechanical(MechanicalMate::Gear { ratio, reverse }),
            alloc::vec![first_axis, second_axis])
    }

    /// 创建凸轮配合。
    pub fn new_cam(cam: MateEntity, follower: MateEntity, cam_type: CamType) -> Self {
        Self::new(MateType::Mechanical(MechanicalMate::Cam { cam_type }), alloc::vec![cam, follower])
    }

    /// 创建铰链配合。
    pub fn new_hinge(first: MateEntity, second: MateEntity, axis: MateEntity,
        angle_limits: Option<(f32, f32)>) -> Self {
        Self::new(MateType::Mechanical(MechanicalMate::Hinge { angle_limits }),
            alloc::vec![first, second, axis])
    }

    /// 创建滑块配合。
    pub fn new_slider(first: MateEntity, second: MateEntity, axis: MateEntity,
        distance_limits: Option<(f32, f32)>) -> Self {
        Self::new(MateType::Mechanical(MechanicalMate::Slider { distance_limits }),
            alloc::vec![first, second, axis])
    }

    /// 创建螺旋耦合配合。
    pub fn new_screw(first: MateEntity, second: MateEntity, axis: MateEntity,
        pitch: f32, right_handed: bool) -> Self {
        Self::new(MateType::Mechanical(MechanicalMate::Screw { pitch, right_handed }),
            alloc::vec![first, second, axis])
    }

    /// 创建万向节配合。
    pub fn new_universal_joint(first_shaft: MateEntity, second_shaft: MateEntity,
        first_cross: MateEntity, second_cross: MateEntity) -> Self {
        Self::new(MateType::Mechanical(MechanicalMate::UniversalJoint),
            alloc::vec![first_shaft, second_shaft, first_cross, second_cross])
    }

    /// 创建齿条齿轮传动配合。
    pub fn new_rack_pinion(pinion: MateEntity, rack: MateEntity,
        pitch_diameter: f32, reverse: bool) -> Self {
        Self::new(MateType::Mechanical(MechanicalMate::RackPinion { pitch_diameter, reverse }),
            alloc::vec![pinion, rack])
    }
}
