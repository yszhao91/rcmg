//! 有向有限圆弧的解析最近点。几何长度单位为 m，参数无量纲。
use super::{ParametricCurve, circular::circular_arc_span, numeric::length, validation::finite};
use crate::scalar::is_finite;
use rcmg_core::{FloatScalar, XYZ};

/// 最近点在有限弧域中的位置。多解时返回起点，调用方可据此保留上次选择。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArcProjectionLocation {
    Start,
    End,
    Interior,
    /// 径向候选在弧外，两个端点等距。
    BothEndpoints,
    /// 查询点在圆轴线上，整段弧等距。
    Axis,
}

/// 参数沿原弧方向递增，起终点分别为 0 和 1。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcProjection<T> {
    pub parameter: T,
    pub point: XYZ<T>,
    pub distance_m: T,
    pub location: ArcProjectionLocation,
}

/// 求解中暂时不等半径的控制点仍可由一般曲线算法求种子。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArcProjectionError {
    NotCircularArc,
    NonFinite,
    Degenerate,
    InconsistentPlane,
    InconsistentRadius,
    NumericRange,
}

impl<T: FloatScalar> ParametricCurve<T> {
    /// 投影到有限圆弧（含端点）。半径相对误差和单位方向的面外分量上限为 32ε。
    /// 不构造长度平方。轴线和弧外端点判别分别在方向空间和弦方向上进行。
    pub fn project_circular_arc(
        &self,
        target: XYZ<T>,
    ) -> Result<ArcProjection<T>, ArcProjectionError> {
        use ArcProjectionError as Error;
        use ArcProjectionLocation as Hit;
        let Self::CircularArc {
            center,
            start,
            end,
            normal,
            clockwise,
        } = *self
        else {
            return Err(Error::NotCircularArc);
        };
        if ![center, start, end, normal, target].into_iter().all(finite) {
            return Err(Error::NonFinite);
        }
        let r = length(start - center);
        let s = length(end - center);
        let n = length(normal);
        let delta = target - center;
        if ![r, s, n].into_iter().all(is_finite) || !finite(delta) {
            return Err(Error::NumericRange);
        }
        if r == T::ZERO || s == T::ZERO || n == T::ZERO || start == end {
            return Err(Error::Degenerate);
        }
        let tolerance = T::from_f64(32.0) * T::EPSILON;
        if (s - r).abs() > tolerance * r.max(s) {
            return Err(Error::InconsistentRadius);
        }
        let axis = normal / n;
        let u = (start - center) / r;
        let w = (end - center) / s;
        if u.dot(axis).abs().max(w.dot(axis).abs()) > tolerance {
            return Err(Error::InconsistentPlane);
        }
        let span = circular_arc_span(center, start, end, normal, clockwise);
        if !is_finite(span) {
            return Err(Error::NumericRange);
        }
        if span == T::ZERO || u == w {
            return Err(Error::Degenerate);
        }
        let v = axis.cross(u);
        let x = delta.dot(u);
        let y = delta.dot(v);
        if !is_finite(x) || !is_finite(y) {
            return Err(Error::NumericRange);
        }
        let (parameter, location) = if target == start {
            (T::ZERO, Hit::Start)
        } else if target == end {
            (T::ONE, Hit::End)
        } else if (x == T::ZERO && y == T::ZERO) || delta.cross(axis) == XYZ::ZERO {
            (T::ZERO, Hit::Axis)
        } else {
            let mut angle = y.atan2(x);
            let tau = T::from_f64(core::f64::consts::TAU);
            if clockwise && angle > T::ZERO {
                angle = angle - tau;
            } else if !clockwise && angle < T::ZERO {
                angle = angle + tau;
            }
            if angle == T::ZERO {
                (T::ZERO, Hit::Start)
            } else if angle == span {
                (T::ONE, Hit::End)
            } else if angle.abs() < span.abs() {
                (angle / span, Hit::Interior)
            } else {
                // 比较径向方向与端点的点积差，消去共同的轴向高度和距离平方。
                let scale = x.abs().max(y.abs());
                let side = (x / scale) * (w.dot(u) - T::ONE) + (y / scale) * w.dot(v);
                if side > T::ZERO {
                    (T::ONE, Hit::End)
                } else if side < T::ZERO {
                    (T::ZERO, Hit::Start)
                } else {
                    (T::ZERO, Hit::BothEndpoints)
                }
            }
        };
        let point = self.point_at(parameter);
        let distance_m = length(point - target);
        if !finite(point) || !is_finite(distance_m) {
            return Err(Error::NumericRange);
        }
        Ok(ArcProjection {
            parameter,
            point,
            distance_m,
            location,
        })
    }
}
