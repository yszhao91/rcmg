//! 可优化几何实体及状态展开。

use super::CurveSolverState;
use rcmg_curve::ParametricCurve;

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 参数曲线上的可优化参数。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone, Copy)]
pub struct CurveParameter {
    pub value: f32,
    pub minimum: f32,
    pub maximum: f32,
    pub periodic: bool,
}

impl CurveParameter {
    /// 从原生曲线导出参数范围及周期策略。输入为原生参数，圆和椭圆用 rad。
    /// 非周期域是否允许端点附近的初值误差由调用方决定，迭代中保留原始值。
    pub fn for_curve(curve: &ParametricCurve, value: f32) -> Option<Self> {
        if !curve.is_valid() || !value.is_finite() {
            return None;
        }
        let (minimum, maximum) = curve.domain();
        let periodic = matches!(
            curve,
            ParametricCurve::Circle { .. }
                | ParametricCurve::Ellipse { .. }
                | ParametricCurve::BSpline { closed: true, .. }
        );
        Some(Self {
            value,
            minimum,
            maximum,
            periodic,
        })
    }

    /// 将参数稳定映射到声明域。
    pub fn resolved(self) -> f32 {
        let span = self.maximum - self.minimum;
        if self.periodic && span > 0.0 {
            self.minimum + (self.value - self.minimum).rem_euclid(span)
        } else {
            self.value.clamp(self.minimum, self.maximum)
        }
    }
}

/// 可参与约束求解的几何实体。
#[cfg_attr(
    feature = "std",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
#[derive(Debug, Clone)]
pub enum GeometricEntity {
    Point(XYZ<f32>),
    Line {
        start: XYZ<f32>,
        end: XYZ<f32>,
    },
    Circle {
        center: XYZ<f32>,
        radius: f32,
        normal: XYZ<f32>,
    },
    Arc {
        center: XYZ<f32>,
        radius: f32,
        start_angle: f32,
        end_angle: f32,
        normal: XYZ<f32>,
    },
    Curve(ParametricCurve),
    Parameter(CurveParameter),
}

impl GeometricEntity {
    /// 验证参数可计算且几何未退化。
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Point(point) => finite_xyz(*point),
            Self::Line { start, end } => finite_xyz(*start) && finite_xyz(*end) && start != end,
            Self::Circle {
                center,
                radius,
                normal,
            } => {
                finite_xyz(*center)
                    && finite_xyz(*normal)
                    && radius.is_finite()
                    && *radius > 1.0e-6
                    && normal.length() > 1.0e-6
            }
            Self::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                normal,
            } => {
                finite_xyz(*center)
                    && finite_xyz(*normal)
                    && radius.is_finite()
                    && *radius > 1.0e-6
                    && start_angle.is_finite()
                    && end_angle.is_finite()
                    && normal.length() > 1.0e-6
            }
            Self::Curve(curve) => curve.is_solver_valid(),
            Self::Parameter(parameter) => {
                parameter.value.is_finite()
                    && parameter.minimum.is_finite()
                    && parameter.maximum.is_finite()
                    && parameter.minimum < parameter.maximum
            }
        }
    }

    /// 有理二次中间极点（索引 1）或 B 样条控制点的无量纲权重。
    pub fn curve_weight(&self, index: usize) -> Option<f32> {
        let Self::Curve(curve) = self else {
            return None;
        };
        super::weight(curve, index).copied()
    }
    /// 圆和圆弧的作者法向，无量纲。未参与方向约束的法向可能不是单位向量。
    pub fn curve_normal(&self) -> Option<XYZ<f32>> {
        super::normal(self)
    }

    /// 返回基础自由度数量。关系按区域追加的形状变量由求解器统一计数。
    pub fn dof_count(&self) -> usize {
        match self {
            Self::Point(_) => 3,
            Self::Line { .. } => 6,
            Self::Circle { .. } => 4,
            Self::Arc { .. } => 6,
            Self::Curve(curve) => curve.dof_count(),
            Self::Parameter(_) => 1,
        }
    }

    /// 展平为优化状态。
    pub fn to_params(&self) -> Vec<f32> {
        match self {
            Self::Point(p) => alloc::vec![p.x, p.y, p.z],
            Self::Line { start, end } => {
                alloc::vec![start.x, start.y, start.z, end.x, end.y, end.z]
            }
            Self::Circle { center, radius, .. } => {
                alloc::vec![center.x, center.y, center.z, *radius]
            }
            Self::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } => alloc::vec![
                center.x,
                center.y,
                center.z,
                *radius,
                *start_angle,
                *end_angle
            ],
            Self::Curve(curve) => curve.to_params(),
            Self::Parameter(parameter) => alloc::vec![parameter.value],
        }
    }

    /// 从优化状态更新实体。
    pub fn from_params(&mut self, params: &[f32]) {
        match self {
            Self::Point(p) => *p = xyz(params, 0),
            Self::Line { start, end } => {
                *start = xyz(params, 0);
                *end = xyz(params, 3);
            }
            Self::Circle { center, radius, .. } => {
                *center = xyz(params, 0);
                *radius = params[3];
            }
            Self::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } => {
                *center = xyz(params, 0);
                *radius = params[3];
                *start_angle = params[4];
                *end_angle = params[5];
            }
            Self::Curve(curve) => curve.apply_solver_params(params),
            Self::Parameter(parameter) => parameter.value = params[0],
        }
    }
}

pub(crate) fn finite_xyz(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn xyz(values: &[f32], offset: usize) -> XYZ<f32> {
    XYZ::new(values[offset], values[offset + 1], values[offset + 2])
}
