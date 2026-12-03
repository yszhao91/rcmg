//! 几何约束与可优化实体的公共数据模型。

#![allow(missing_docs)]

mod constraint;
mod curve;
mod entity;
mod metadata;
mod remap;
mod validation;

pub use constraint::Constraint;
pub use curve::{
    ClosedCurveSegment, CurveEditError, CurveIntersection, CurveJet, CurveOffsetApproximation,
    LineParameterDomain, ParametricCurve,
};
pub use entity::{CurveParameter, GeometricEntity};
pub(crate) use remap::remap_constraint;

/// 求解器内部实体 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub usize);

/// 笛卡尔坐标轴。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintAxis {
    X,
    Y,
    Z,
}

/// 角度尺寸的稳定多解分支。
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TangentMode {
    External,
    Internal,
}

/// 曲线切向的方向关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TangentAlignment {
    Any,
    Same,
    Opposite,
}

/// 参数曲线连续阶次。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContinuityOrder {
    G0,
    G1,
    G2,
}

/// 参数曲线可被稳定引用的控制元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveControl {
    Start,
    End,
    Center,
    Rim,
    Major,
    Minor,
    Control(usize),
}
