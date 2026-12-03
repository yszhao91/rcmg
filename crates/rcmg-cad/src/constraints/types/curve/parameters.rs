//! 原参数曲线求解状态展开与回写，不改变参数顺序。

use super::ParametricCurve;
use alloc::vec::Vec;
use rcmg_core::XYZ;

impl ParametricCurve {
    pub fn to_params(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.dof_count());
        match self {
            Self::Line { start, end } => push_points(&mut out, &[*start, *end]),
            Self::Circle { center, rim, .. } => push_points(&mut out, &[*center, *rim]),
            Self::CircularArc {
                center, start, end, ..
            }
            | Self::RationalQuadratic {
                start: center,
                control: start,
                end,
                ..
            } => push_three(&mut out, [*center, *start, *end]),
            Self::Parabola {
                vertex,
                axis,
                lateral,
                min_parameter,
                max_parameter,
            } => {
                push_three(&mut out, [*vertex, *axis, *lateral]);
                out.extend([*min_parameter, *max_parameter]);
            }
            Self::Hyperbola {
                center,
                major,
                minor,
                min_parameter,
                max_parameter,
                ..
            } => {
                push_three(&mut out, [*center, *major, *minor]);
                out.extend([*min_parameter, *max_parameter]);
            }
            Self::Ellipse {
                center,
                major,
                minor,
            } => push_three(&mut out, [*center, *major, *minor]),
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                ..
            } => {
                push_three(&mut out, [*center, *major, *minor]);
                out.extend([*start_angle, *end_angle]);
            }
            Self::Bezier { control_points } | Self::BSpline { control_points, .. } => {
                push_points(&mut out, control_points)
            }
        }
        out
    }

    pub fn from_params(&mut self, values: &[f32]) {
        match self {
            Self::Line { start, end }
            | Self::Circle {
                center: start,
                rim: end,
                ..
            } => {
                *start = xyz(values, 0);
                *end = xyz(values, 3);
            }
            Self::CircularArc {
                center, start, end, ..
            }
            | Self::RationalQuadratic {
                start: center,
                control: start,
                end,
                ..
            } => set_three(values, center, start, end),
            Self::Parabola {
                vertex,
                axis,
                lateral,
                min_parameter,
                max_parameter,
            } => {
                set_three(values, vertex, axis, lateral);
                *min_parameter = values[9];
                *max_parameter = values[10];
            }
            Self::Hyperbola {
                center,
                major,
                minor,
                min_parameter,
                max_parameter,
                ..
            } => {
                set_three(values, center, major, minor);
                *min_parameter = values[9];
                *max_parameter = values[10];
            }
            Self::Ellipse {
                center,
                major,
                minor,
            } => set_three(values, center, major, minor),
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                ..
            } => {
                set_three(values, center, major, minor);
                *start_angle = values[9];
                *end_angle = values[10];
            }
            Self::Bezier { control_points } | Self::BSpline { control_points, .. } => {
                set_points(values, control_points)
            }
        }
    }
}

fn push_points(out: &mut Vec<f32>, points: &[XYZ<f32>]) {
    for p in points {
        out.extend([p.x, p.y, p.z]);
    }
}
fn push_three(out: &mut Vec<f32>, points: [XYZ<f32>; 3]) {
    push_points(out, &points);
}
fn set_points(values: &[f32], points: &mut [XYZ<f32>]) {
    for (i, p) in points.iter_mut().enumerate() {
        *p = xyz(values, i * 3);
    }
}
fn set_three(values: &[f32], a: &mut XYZ<f32>, b: &mut XYZ<f32>, c: &mut XYZ<f32>) {
    *a = xyz(values, 0);
    *b = xyz(values, 3);
    *c = xyz(values, 6);
}
fn xyz(values: &[f32], offset: usize) -> XYZ<f32> {
    XYZ::new(values[offset], values[offset + 1], values[offset + 2])
}
