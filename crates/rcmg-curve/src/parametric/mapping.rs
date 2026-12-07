//! 同一曲线数据的显式标量映射；不引入第二份曲线模型。
use super::ParametricCurve;
use rcmg_core::XYZ;

impl<T> ParametricCurve<T> {
    /// 显式映射每个空间/参数/权重标量，保留次数、方向和闭合元数据。
    ///
    /// 映射拥有新Vec；不改变原曲线。调用者负责转换精度及重新is_valid校验。
    /// 本方法不猜测单位：仅长度换算时不能同时缩放参数、法向与权重。
    pub fn map_scalar<U>(&self, mut map: impl FnMut(&T) -> U) -> ParametricCurve<U> {
        match self {
            Self::Line { start, end } => ParametricCurve::Line {
                start: point(start, &mut map),
                end: point(end, &mut map),
            },
            Self::Circle {
                center,
                rim,
                normal,
            } => ParametricCurve::Circle {
                center: point(center, &mut map),
                rim: point(rim, &mut map),
                normal: point(normal, &mut map),
            },
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                clockwise,
            } => ParametricCurve::CircularArc {
                center: point(center, &mut map),
                start: point(start, &mut map),
                end: point(end, &mut map),
                normal: point(normal, &mut map),
                clockwise: *clockwise,
            },
            Self::Parabola {
                vertex,
                axis,
                lateral,
                min_parameter,
                max_parameter,
            } => ParametricCurve::Parabola {
                vertex: point(vertex, &mut map),
                axis: point(axis, &mut map),
                lateral: point(lateral, &mut map),
                min_parameter: map(min_parameter),
                max_parameter: map(max_parameter),
            },
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                min_parameter,
                max_parameter,
            } => ParametricCurve::Hyperbola {
                center: point(center, &mut map),
                major: point(major, &mut map),
                minor: point(minor, &mut map),
                branch: *branch,
                min_parameter: map(min_parameter),
                max_parameter: map(max_parameter),
            },
            Self::Ellipse {
                center,
                major,
                minor,
            } => ParametricCurve::Ellipse {
                center: point(center, &mut map),
                major: point(major, &mut map),
                minor: point(minor, &mut map),
            },
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                clockwise,
            } => ParametricCurve::EllipticArc {
                center: point(center, &mut map),
                major: point(major, &mut map),
                minor: point(minor, &mut map),
                start_angle: map(start_angle),
                end_angle: map(end_angle),
                clockwise: *clockwise,
            },
            Self::RationalQuadratic {
                start,
                control,
                end,
                weight,
            } => ParametricCurve::RationalQuadratic {
                start: point(start, &mut map),
                control: point(control, &mut map),
                end: point(end, &mut map),
                weight: map(weight),
            },
            Self::Bezier { control_points } => ParametricCurve::Bezier {
                control_points: control_points.iter().map(|p| point(p, &mut map)).collect(),
            },
            Self::BSpline {
                degree,
                control_points,
                knots,
                weights,
                closed,
            } => ParametricCurve::BSpline {
                degree: *degree,
                control_points: control_points.iter().map(|p| point(p, &mut map)).collect(),
                knots: knots.iter().map(&mut map).collect(),
                weights: weights.iter().map(map).collect(),
                closed: *closed,
            },
        }
    }
}

fn point<T, U>(p: &XYZ<T>, map: &mut impl FnMut(&T) -> U) -> XYZ<U> {
    XYZ {
        x: map(&p.x),
        y: map(&p.y),
        z: map(&p.z),
    }
}
