//! 原参数曲线数据与微分结果定义，保持公开路径。

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 曲线在参数处的位置、一阶导数和二阶导数。
#[derive(Debug, Clone, Copy)]
pub struct CurveJet {
    pub point: XYZ<f32>,
    pub first: XYZ<f32>,
    pub second: XYZ<f32>,
}

/// 求解器原生参数曲线。
#[derive(Debug, Clone, PartialEq)]
pub enum ParametricCurve {
    Line {
        start: XYZ<f32>,
        end: XYZ<f32>,
    },
    Circle {
        center: XYZ<f32>,
        rim: XYZ<f32>,
        normal: XYZ<f32>,
    },
    CircularArc {
        center: XYZ<f32>,
        start: XYZ<f32>,
        end: XYZ<f32>,
        normal: XYZ<f32>,
        clockwise: bool,
    },
    Parabola {
        vertex: XYZ<f32>,
        axis: XYZ<f32>,
        lateral: XYZ<f32>,
        min_parameter: f32,
        max_parameter: f32,
    },
    Hyperbola {
        center: XYZ<f32>,
        major: XYZ<f32>,
        minor: XYZ<f32>,
        branch: i8,
        min_parameter: f32,
        max_parameter: f32,
    },
    RationalQuadratic {
        start: XYZ<f32>,
        control: XYZ<f32>,
        end: XYZ<f32>,
        weight: f32,
    },
    Ellipse {
        center: XYZ<f32>,
        major: XYZ<f32>,
        minor: XYZ<f32>,
    },
    EllipticArc {
        center: XYZ<f32>,
        major: XYZ<f32>,
        minor: XYZ<f32>,
        start_angle: f32,
        end_angle: f32,
        clockwise: bool,
    },
    Bezier {
        control_points: Vec<XYZ<f32>>,
    },
    BSpline {
        degree: usize,
        control_points: Vec<XYZ<f32>>,
        knots: Vec<f32>,
        weights: Vec<f32>,
        closed: bool,
    },
}
