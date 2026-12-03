//! 原仿射重参数化与解析类型保持。

use crate::{ParametricCurve2D, pcurve::PCurveError};
use alloc::vec::Vec;

impl ParametricCurve2D {
    /// 构造 `result(t) = self(scale * t + offset)`，且不改变曲线几何轨迹。
    pub fn affine_reparameterized(&self, scale: f32, offset: f32) -> Result<Self, PCurveError> {
        self.validate()?;
        // scale是原生参数域之比，不是空间长度；Line有限非零比例不受无量纲EPS限制。
        // 变换后的方向/原点仍由唯一validate拒绝下溢坍缩和非有限结果。
        if !scale.is_finite()
            || !offset.is_finite()
            || scale == 0.0
            || (!matches!(self, Self::Line { .. }) && scale.abs() <= f32::EPSILON)
        {
            return Err(PCurveError::InvalidParameterMap);
        }
        let result = match self {
            Self::Line { origin, direction } => Self::Line {
                origin: [
                    origin[0] + direction[0] * offset,
                    origin[1] + direction[1] * offset,
                ],
                direction: [direction[0] * scale, direction[1] * scale],
            },
            Self::CircularArc { center, radius } => {
                reparameterize_angular(*center, [*radius, 0.0], [0.0, *radius], scale, offset)?
            }
            Self::EllipseArc {
                center,
                axis_u,
                axis_v,
            } => reparameterize_angular(*center, *axis_u, *axis_v, scale, offset)?,
            Self::Nurbs {
                degree,
                control_points,
                weights,
                knots,
            } => reparameterize_nurbs(*degree, control_points, weights, knots, scale, offset),
            Self::AdaptivePolyline {
                parameters,
                points,
                max_deviation,
            } => Self::AdaptivePolyline {
                parameters: parameters
                    .iter()
                    .map(|parameter| (*parameter - offset) / scale)
                    .collect(),
                points: points.clone(),
                max_deviation: *max_deviation,
            },
        };
        result.validate()?;
        Ok(result)
    }
}

fn reparameterize_angular(
    center: [f32; 2],
    axis_u: [f32; 2],
    axis_v: [f32; 2],
    scale: f32,
    offset: f32,
) -> Result<ParametricCurve2D, PCurveError> {
    if (scale.abs() - 1.0).abs() > f32::EPSILON * 32.0 {
        return Err(PCurveError::InvalidParameterMap);
    }
    let cosine = offset.cos();
    let sine = offset.sin();
    let direction = scale.signum();
    Ok(ParametricCurve2D::EllipseArc {
        center,
        axis_u: [
            axis_u[0] * cosine + axis_v[0] * sine,
            axis_u[1] * cosine + axis_v[1] * sine,
        ],
        axis_v: [
            direction * (-axis_u[0] * sine + axis_v[0] * cosine),
            direction * (-axis_u[1] * sine + axis_v[1] * cosine),
        ],
    })
}

fn reparameterize_nurbs(
    degree: usize,
    control_points: &[[f32; 2]],
    weights: &[f32],
    knots: &[f32],
    scale: f32,
    offset: f32,
) -> ParametricCurve2D {
    let map_knot = |knot: &f32| (*knot - offset) / scale;
    if scale > 0.0 {
        ParametricCurve2D::Nurbs {
            degree,
            control_points: control_points.to_vec(),
            weights: weights.to_vec(),
            knots: knots.iter().map(map_knot).collect(),
        }
    } else {
        ParametricCurve2D::Nurbs {
            degree,
            control_points: control_points.iter().rev().copied().collect::<Vec<_>>(),
            weights: weights.iter().rev().copied().collect(),
            knots: knots.iter().rev().map(map_knot).collect(),
        }
    }
}
