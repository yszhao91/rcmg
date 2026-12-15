//! 原生参数曲线数据；不拥有宿主实体、求解状态或作者历史。

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 原生参数曲线，默认f32，原生f64直接承载数据，长度统一为m。
///
/// Circle/Ellipse参数为rad；Line/弧段/Bezier/有理二次为`[0,1]`；
/// 抛物线/双曲线保留显式范围，BSpline保留原生节点域。
/// normal/branch/clockwise/closed无量纲；major/minor/axis/lateral是m向量，
/// 不是世界控制点。数学合法性先调用is_valid；热路径不重复检查。
/// 本类型不承诺序列化ABI，宿主存档仍由各自作者边界负责。
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, PartialEq)]
pub enum ParametricCurve<T = f32> {
    /// 直线闭段，原生参数`[0,1]`。
    Line { start: XYZ<T>, end: XYZ<T> },
    /// 有向圆，rim为世界点，normal无量纲。
    Circle {
        center: XYZ<T>,
        rim: XYZ<T>,
        normal: XYZ<T>,
    },
    /// 保留显式端点及方向的圆弧，参数`[0,1]`。
    CircularArc {
        center: XYZ<T>,
        start: XYZ<T>,
        end: XYZ<T>,
        normal: XYZ<T>,
        clockwise: bool,
    },
    /// 抛物线：vertex + axis*t² + lateral*t。
    Parabola {
        vertex: XYZ<T>,
        axis: XYZ<T>,
        lateral: XYZ<T>,
        min_parameter: T,
        max_parameter: T,
    },
    /// 双曲线：center + branch*major*cosh(t) + minor*sinh(t)。
    Hyperbola {
        center: XYZ<T>,
        major: XYZ<T>,
        minor: XYZ<T>,
        branch: i8,
        min_parameter: T,
        max_parameter: T,
    },
    /// 首尾权重为1的有理二次，weight>-1保证闭域无极点。
    RationalQuadratic {
        start: XYZ<T>,
        control: XYZ<T>,
        end: XYZ<T>,
        weight: T,
    },
    /// 椭圆，原生参数rad。
    Ellipse {
        center: XYZ<T>,
        major: XYZ<T>,
        minor: XYZ<T>,
    },
    /// 定向椭圆弧，起止角rad，原生参数`[0,1]`。
    EllipticArc {
        center: XYZ<T>,
        major: XYZ<T>,
        minor: XYZ<T>,
        start_angle: T,
        end_angle: T,
        clockwise: bool,
    },
    /// 任意次Bezier，至少两个有限控制点，允许常量曲线。
    Bezier { control_points: Vec<XYZ<T>> },
    /// 正权有理B-Spline，保原生节点及闭合回绕策略。
    BSpline {
        degree: usize,
        control_points: Vec<XYZ<T>>,
        knots: Vec<T>,
        weights: Vec<T>,
        closed: bool,
    },
}
