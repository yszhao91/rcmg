//! 配合领域共享值类型。

/// 实体方向对齐方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// 法向或轴向同向。
    Aligned,
    /// 法向或轴向反向。
    AntiAligned,
}

/// 限制配合的标量类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitType {
    /// 线性距离限制。
    Distance,
    /// 角度限制。
    Angle,
}

/// 凸轮几何类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CamType {
    /// 盘形凸轮。
    Disk,
    /// 圆柱凸轮。
    Cylindrical,
    /// 平面凸轮。
    Planar,
}

/// 配合求解生命周期状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MateStatus {
    /// 尚未求解。
    Unresolved,
    /// 已满足。
    Resolved,
    /// 与其他配合形成过约束。
    OverConstrained,
    /// 系统仍有剩余自由度。
    UnderConstrained,
    /// 数值或定义求解失败。
    Failed,
    /// 已禁用。
    Disabled,
}
