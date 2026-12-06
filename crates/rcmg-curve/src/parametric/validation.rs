//! 曲线数学结构准入；不引入求解器的m尺度门槛。
use super::ParametricCurve;
use rcmg_core::XYZ;

impl ParametricCurve {
    /// 验证有限数据与原生参数域。允许常量线/Bezier及微小合法几何。
    ///
    /// 这是数学结构合同，不保证给定浮点范围内所有运算都无溢出，也不证明
    /// 曲线正则、无自交或平面。热路径要求调用者在更新输入后先验校验。
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Line { start, end } => finite(*start) && finite(*end),
            Self::Circle {
                center,
                rim,
                normal,
            } => circular(*center, *rim, *normal),
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                ..
            } => circular(*center, *start, *normal) && finite(*end) && *center != *end,
            Self::Parabola {
                vertex,
                axis,
                lateral,
                min_parameter,
                max_parameter,
            } => axes(*vertex, *axis, *lateral) && range(*min_parameter, *max_parameter),
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                min_parameter,
                max_parameter,
            } => {
                axes(*center, *major, *minor)
                    && matches!(branch, -1 | 1)
                    && range(*min_parameter, *max_parameter)
            }
            Self::RationalQuadratic {
                start,
                control,
                end,
                weight,
            } => {
                // Bernstein分母最小值：(1+w)/2（w<=1），w>-1才在[0,1]无极点。
                finite(*start)
                    && finite(*control)
                    && finite(*end)
                    && weight.is_finite()
                    && *weight > -1.0
            }
            Self::Ellipse {
                center,
                major,
                minor,
            } => axes(*center, *major, *minor),
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                ..
            } => {
                axes(*center, *major, *minor)
                    && start_angle.is_finite()
                    && end_angle.is_finite()
                    && start_angle != end_angle
            }
            Self::Bezier { control_points } => {
                control_points.len() >= 2 && control_points.iter().copied().all(finite)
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
                    && control_points
                        .len()
                        .checked_add(*degree)
                        .and_then(|v| v.checked_add(1))
                        == Some(knots.len())
                    && weights.len() == control_points.len()
                    && control_points.iter().copied().all(finite)
                    && weights.iter().all(|v| v.is_finite() && *v > 0.0)
                    && knots.iter().all(|v| v.is_finite())
                    && knots.windows(2).all(|v| v[0] <= v[1])
                    && knots[*degree] < knots[control_points.len()]
            }
        }
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
fn range(start: f32, end: f32) -> bool {
    start.is_finite() && end.is_finite() && start < end
}
fn direction(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let scale = value.x.abs().max(value.y.abs()).max(value.z.abs());
    (finite(value) && scale > 0.0).then(|| value / scale)
}
fn axes(origin: XYZ<f32>, first: XYZ<f32>, second: XYZ<f32>) -> bool {
    let (Some(a), Some(b)) = (direction(first), direction(second)) else {
        return false;
    };
    finite(origin) && a.cross(b) != XYZ::ZERO
}
fn circular(center: XYZ<f32>, rim: XYZ<f32>, normal: XYZ<f32>) -> bool {
    finite(center) && finite(rim) && axes(center, rim - center, normal)
}
