//! CAD约束的实体索引与关系策略；保留原公共路径及求解含义。

/// 求解器内部实体 ID。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub usize);

/// 笛卡尔坐标轴。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintAxis {
    X,
    Y,
    Z,
}

/// 角度尺寸的稳定多解分支。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AngleBranch {
    /// 两方向之间位于 `[0, π]` 的最小夹角。
    #[default]
    Minor,
    /// 与最小夹角互补、位于 `[π, 2π]` 的反角。
    Reflex,
    /// 绕给定平面法向从第一方向逆时针量取。
    CounterClockwise,
    /// 绕给定平面法向从第一方向顺时针量取。
    Clockwise,
}

/// 尺寸相对于有向支撑直线的稳定侧向分支。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DistanceSide {
    /// 仅约束绝对距离，兼容不区分侧向的模型。
    #[default]
    Unsigned,
    /// 沿草图法向观察时位于直线起点到终点方向的左侧。
    Left,
    /// 沿草图法向观察时位于直线起点到终点方向的右侧。
    Right,
}

/// 圆间相切模式。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TangentMode {
    External,
    Internal,
}

/// 曲线切向的方向关系。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TangentAlignment {
    Any,
    Same,
    Opposite,
}

/// 参数曲线连续阶次。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContinuityOrder {
    G0,
    G1,
    G2,
}
