//! 原控制选择：轴返回世界控制点；越界或未定义选择返回None。
use super::ParametricCurve;
use crate::CurveControl;
use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;

impl<T: DifferentiableScalar> ParametricCurve<T> {
    /// 获取具名世界控制点（m）；不把轴向量当点，未定义选择返回None。
    pub fn control_point(&self, control: CurveControl) -> Option<XYZ<T>> {
        match (self, control) {
            (Self::Line { start, .. }, CurveControl::Start)
            | (Self::CircularArc { start, .. }, CurveControl::Start)
            | (Self::RationalQuadratic { start, .. }, CurveControl::Start) => Some(start.clone()),
            (Self::Line { end, .. }, CurveControl::End)
            | (Self::CircularArc { end, .. }, CurveControl::End)
            | (Self::RationalQuadratic { end, .. }, CurveControl::End) => Some(end.clone()),
            (
                Self::Circle { center, .. }
                | Self::CircularArc { center, .. }
                | Self::Ellipse { center, .. }
                | Self::EllipticArc { center, .. }
                | Self::Hyperbola { center, .. },
                CurveControl::Center,
            ) => Some(center.clone()),
            (Self::Parabola { vertex, .. }, CurveControl::Center) => Some(vertex.clone()),
            (Self::Circle { rim, .. }, CurveControl::Rim) => Some(rim.clone()),
            (
                Self::Ellipse { center, major, .. }
                | Self::EllipticArc { center, major, .. }
                | Self::Hyperbola { center, major, .. },
                CurveControl::Major,
            ) => Some(center.clone() + major.clone()),
            (Self::Parabola { vertex, axis, .. }, CurveControl::Major) => {
                Some(vertex.clone() + axis.clone())
            }
            (
                Self::Ellipse { center, minor, .. }
                | Self::EllipticArc { center, minor, .. }
                | Self::Hyperbola { center, minor, .. },
                CurveControl::Minor,
            ) => Some(center.clone() + minor.clone()),
            (
                Self::Parabola {
                    vertex, lateral, ..
                },
                CurveControl::Minor,
            ) => Some(vertex.clone() + lateral.clone()),
            (
                Self::EllipticArc {
                    center,
                    major,
                    minor,
                    start_angle,
                    ..
                },
                CurveControl::Start,
            ) => Some(
                center.clone()
                    + major.clone() * start_angle.clone().cos()
                    + minor.clone() * start_angle.clone().sin(),
            ),
            (
                Self::EllipticArc {
                    center,
                    major,
                    minor,
                    end_angle,
                    ..
                },
                CurveControl::End,
            ) => Some(
                center.clone()
                    + major.clone() * end_angle.clone().cos()
                    + minor.clone() * end_angle.clone().sin(),
            ),
            (
                Self::Parabola { min_parameter, .. } | Self::Hyperbola { min_parameter, .. },
                CurveControl::Start,
            ) => Some(self.point_at(min_parameter.clone())),
            (
                Self::Parabola { max_parameter, .. } | Self::Hyperbola { max_parameter, .. },
                CurveControl::End,
            ) => Some(self.point_at(max_parameter.clone())),
            (Self::RationalQuadratic { control, .. }, CurveControl::Control(1)) => {
                Some(control.clone())
            }
            (
                Self::Bezier { control_points } | Self::BSpline { control_points, .. },
                CurveControl::Control(index),
            ) => control_points.get(index).cloned(),
            (_, CurveControl::Start) => Some(self.point_at(self.domain().0)),
            (_, CurveControl::End) => Some(self.point_at(self.domain().1)),
            _ => None,
        }
    }
}
