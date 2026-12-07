//! 原控制选择：轴返回世界控制点；越界或未定义选择返回None。
use super::ParametricCurve;
use crate::CurveControl;
use rcmg_core::{FloatScalar, XYZ};

impl<T: FloatScalar> ParametricCurve<T> {
    /// 获取具名世界控制点（m）；不把轴向量当点，未定义选择返回None。
    pub fn control_point(&self, control: CurveControl) -> Option<XYZ<T>> {
        match (self, control) {
            (Self::Line { start, .. }, CurveControl::Start)
            | (Self::CircularArc { start, .. }, CurveControl::Start)
            | (Self::RationalQuadratic { start, .. }, CurveControl::Start) => Some(*start),
            (Self::Line { end, .. }, CurveControl::End)
            | (Self::CircularArc { end, .. }, CurveControl::End)
            | (Self::RationalQuadratic { end, .. }, CurveControl::End) => Some(*end),
            (
                Self::Circle { center, .. }
                | Self::CircularArc { center, .. }
                | Self::Ellipse { center, .. }
                | Self::EllipticArc { center, .. }
                | Self::Hyperbola { center, .. },
                CurveControl::Center,
            ) => Some(*center),
            (Self::Parabola { vertex, .. }, CurveControl::Center) => Some(*vertex),
            (Self::Circle { rim, .. }, CurveControl::Rim) => Some(*rim),
            (
                Self::Ellipse { center, major, .. }
                | Self::EllipticArc { center, major, .. }
                | Self::Hyperbola { center, major, .. },
                CurveControl::Major,
            ) => Some(*center + *major),
            (Self::Parabola { vertex, axis, .. }, CurveControl::Major) => Some(*vertex + *axis),
            (
                Self::Ellipse { center, minor, .. }
                | Self::EllipticArc { center, minor, .. }
                | Self::Hyperbola { center, minor, .. },
                CurveControl::Minor,
            ) => Some(*center + *minor),
            (
                Self::Parabola {
                    vertex, lateral, ..
                },
                CurveControl::Minor,
            ) => Some(*vertex + *lateral),
            (
                Self::EllipticArc {
                    center,
                    major,
                    minor,
                    start_angle,
                    ..
                },
                CurveControl::Start,
            ) => Some(*center + *major * start_angle.cos() + *minor * start_angle.sin()),
            (
                Self::EllipticArc {
                    center,
                    major,
                    minor,
                    end_angle,
                    ..
                },
                CurveControl::End,
            ) => Some(*center + *major * end_angle.cos() + *minor * end_angle.sin()),
            (
                Self::Parabola { min_parameter, .. } | Self::Hyperbola { min_parameter, .. },
                CurveControl::Start,
            ) => Some(self.point_at(*min_parameter)),
            (
                Self::Parabola { max_parameter, .. } | Self::Hyperbola { max_parameter, .. },
                CurveControl::End,
            ) => Some(self.point_at(*max_parameter)),
            (Self::RationalQuadratic { control, .. }, CurveControl::Control(1)) => Some(*control),
            (
                Self::Bezier { control_points } | Self::BSpline { control_points, .. },
                CurveControl::Control(index),
            ) => control_points.get(index).copied(),
            _ => None,
        }
    }
}
