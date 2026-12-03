//! 配合实例、标识和持久状态。

use alloc::{string::String, vec::Vec};
use rcmg_geometry::CoordinateSystem;

use super::{MateEntity, MateStatus, MateType};

/// 配合约束稳定标识。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MateId(pub u64);

impl MateId {
    /// 从持久化整数创建标识。
    pub fn new(id: u64) -> Self { Self(id) }

    /// 返回持久化整数。
    pub fn raw(&self) -> u64 { self.0 }
}

/// 锁定配合中第二组件相对第一组件的目标坐标架。
#[derive(Debug, Clone, Copy)]
pub struct MateLockTarget {
    /// 第二组件在第一组件坐标系中的目标相对坐标架。
    pub relative: CoordinateSystem,
}

impl MateLockTarget {
    /// 从目标相对坐标架创建锁定目标。
    pub fn new(relative: CoordinateSystem) -> Self { Self { relative } }
}

/// 配合创建时捕获的稳定参考状态。
///
/// 相对坐标架服务于锁定/固定配合，标量偏移服务于齿轮、齿条、螺旋和线性
/// 耦合等运动关系。统一状态避免每类配合维护独立旁路表。
#[derive(Debug, Clone, Copy, Default)]
pub struct MateReferenceState {
    /// 锁定或固定配合捕获的相对坐标架。
    pub relative_frame: Option<CoordinateSystem>,
    /// 传动配合捕获的标量零相位。
    pub scalar_offset: Option<f32>,
}

impl MateReferenceState {
    /// 设置锁定或固定配合的相对坐标架。
    pub fn with_relative_frame(mut self, frame: CoordinateSystem) -> Self {
        self.relative_frame = Some(frame);
        self
    }

    /// 设置传动配合的标量零相位。
    pub fn with_scalar_offset(mut self, offset: f32) -> Self {
        self.scalar_offset = Some(offset);
        self
    }

    /// 验证持久参考状态可安全用于旋转、投影和数值微分。
    pub fn is_valid(&self) -> bool {
        if self.scalar_offset.is_some_and(|value| !value.is_finite()) {
            return false;
        }
        self.relative_frame.is_none_or(valid_frame)
    }
}

fn valid_frame(frame: CoordinateSystem) -> bool {
    let vectors = [frame.origin, frame.x_axis, frame.y_axis, frame.z_axis];
    if vectors.iter().any(|value| {
        !value.x.is_finite() || !value.y.is_finite() || !value.z.is_finite()
    }) {
        return false;
    }
    let unit = |value: rcmg_core::XYZ<f32>| (value.length() - 1.0).abs() <= 1.0e-3;
    unit(frame.x_axis)
        && unit(frame.y_axis)
        && unit(frame.z_axis)
        && frame.x_axis.dot(frame.y_axis).abs() <= 1.0e-3
        && frame.y_axis.dot(frame.z_axis).abs() <= 1.0e-3
        && frame.z_axis.dot(frame.x_axis).abs() <= 1.0e-3
        && frame.x_axis.cross(frame.y_axis).dot(frame.z_axis) >= 1.0 - 1.0e-3
}

/// 两个或多个零件实例之间的配合关系。
#[derive(Debug, Clone)]
pub struct MateConstraint {
    /// 配合标识。
    pub id: MateId,
    /// 用户可编辑名称。
    pub name: String,
    /// 配合语义。
    pub mate_type: MateType,
    /// 按配合类型约定排序的选择实体。
    pub entities: Vec<MateEntity>,
    /// 最近一次求解状态。
    pub status: MateStatus,
    /// 是否参与求解。
    pub enabled: bool,
    /// 是否仅作为测量参考而不参与求解。
    pub is_reference: bool,
    /// 求解优先级，数值越大优先级越高。
    pub priority: u8,
}

impl MateConstraint {
    pub(super) fn new(mate_type: MateType, entities: Vec<MateEntity>) -> Self {
        Self {
            id: MateId::new(0),
            name: String::new(),
            mate_type,
            entities,
            status: MateStatus::Unresolved,
            enabled: true,
            is_reference: false,
            priority: 128,
        }
    }

    /// 设置用户名称。
    pub fn with_name(mut self, name: impl Into<String>) -> Self { self.name = name.into(); self }

    /// 设置求解优先级。
    pub fn with_priority(mut self, priority: u8) -> Self { self.priority = priority; self }

    /// 返回该配合约束消除的相对自由度数量。
    pub fn constrained_dof(&self) -> usize { self.mate_type.constrained_dof() }

    /// 验证选择实体数量是否满足具体配合契约。
    pub fn is_valid(&self) -> bool { self.mate_type.validate_entities(&self.entities) }
}
