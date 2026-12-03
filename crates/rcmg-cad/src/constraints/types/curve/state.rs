//! 原参数曲线合法性、原生参数域和自由度。

use super::super::entity::finite_xyz;
use super::ParametricCurve;
use core::f32::consts::TAU;
use rcmg_core::XYZ;

impl ParametricCurve {
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Line { start, end } => {
                finite_xyz(*start) && finite_xyz(*end) && (*end - *start).length() > 1.0e-6
            }
            Self::Circle {
                center,
                rim,
                normal,
            } => {
                finite_xyz(*center)
                    && finite_xyz(*rim)
                    && valid_normal(*normal)
                    && (*rim - *center).length() > 1.0e-6
            }
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                ..
            } => {
                finite_xyz(*center)
                    && finite_xyz(*start)
                    && finite_xyz(*end)
                    && valid_normal(*normal)
                    && (*start - *center).length() > 1.0e-6
                    && (*end - *center).length() > 1.0e-6
                    && (*end - *start).length() > 1.0e-6
            }
            Self::Parabola {
                vertex,
                axis,
                lateral,
                min_parameter,
                max_parameter,
            } => {
                valid_axes(*vertex, *axis, *lateral) && valid_range(*min_parameter, *max_parameter)
            }
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                min_parameter,
                max_parameter,
            } => {
                valid_axes(*center, *major, *minor)
                    && matches!(branch, -1 | 1)
                    && valid_range(*min_parameter, *max_parameter)
            }
            Self::RationalQuadratic {
                start,
                control,
                end,
                weight,
            } => {
                finite_xyz(*start)
                    && finite_xyz(*control)
                    && finite_xyz(*end)
                    && (*end - *start).length() > 1.0e-6
                    && weight.is_finite()
                    && weight.abs() > 1.0e-6
            }
            Self::Ellipse {
                center,
                major,
                minor,
            } => valid_axes(*center, *major, *minor),
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                ..
            } => {
                valid_axes(*center, *major, *minor)
                    && start_angle.is_finite()
                    && end_angle.is_finite()
                    && start_angle != end_angle
            }
            Self::Bezier { control_points } => {
                control_points.len() >= 2 && control_points.iter().copied().all(finite_xyz)
            }
            Self::BSpline {
                degree,
                control_points,
                knots,
                weights,
                ..
            } => {
                *degree > 0
                    && control_points.len() > *degree
                    && weights.len() == control_points.len()
                    && knots.len() == control_points.len() + degree + 1
                    && control_points.iter().copied().all(finite_xyz)
                    && weights.iter().all(|v| v.is_finite() && *v > 0.0)
                    && knots.windows(2).all(|v| v[0].is_finite() && v[0] <= v[1])
            }
        }
    }

    pub fn domain(&self) -> (f32, f32) {
        match self {
            Self::Line { .. }
            | Self::CircularArc { .. }
            | Self::EllipticArc { .. }
            | Self::RationalQuadratic { .. } => (0.0, 1.0),
            Self::Circle { .. } | Self::Ellipse { .. } => (0.0, TAU),
            Self::Parabola {
                min_parameter,
                max_parameter,
                ..
            }
            | Self::Hyperbola {
                min_parameter,
                max_parameter,
                ..
            } => (*min_parameter, *max_parameter),
            Self::Bezier { .. } => (0.0, 1.0),
            Self::BSpline {
                degree,
                control_points,
                knots,
                ..
            } => (knots[*degree], knots[control_points.len()]),
        }
    }

    pub fn dof_count(&self) -> usize {
        match self {
            Self::Line { .. } | Self::Circle { .. } => 6,
            Self::CircularArc { .. } | Self::Ellipse { .. } | Self::RationalQuadratic { .. } => 9,
            Self::Parabola { .. } | Self::Hyperbola { .. } | Self::EllipticArc { .. } => 11,
            Self::Bezier { control_points } | Self::BSpline { control_points, .. } => {
                control_points.len() * 3
            }
        }
    }
}

fn valid_normal(value: XYZ<f32>) -> bool {
    finite_xyz(value) && value.length() > 1.0e-6
}
fn valid_axes(origin: XYZ<f32>, first: XYZ<f32>, second: XYZ<f32>) -> bool {
    finite_xyz(origin)
        && finite_xyz(first)
        && finite_xyz(second)
        && first.length() > 1.0e-6
        && second.length() > 1.0e-6
        && first.cross(second).length() > 1.0e-6
}
fn valid_range(minimum: f32, maximum: f32) -> bool {
    minimum.is_finite() && maximum.is_finite() && maximum - minimum > 1.0e-6
}
