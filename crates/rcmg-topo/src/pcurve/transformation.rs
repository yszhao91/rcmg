//! 原生二维参数曲线的空间仿射变换；一维t/knots不变，不与重参数化混淆。
use crate::{ParametricCurve2D, pcurve::PCurveError};
use rcmg_core::{Mat3, XYZ};

impl ParametricCurve2D {
    /// 用列主序齐次矩阵变换UV；矩阵须有限、仿射且二维线性部可逆。
    /// 解析/NURBS系数以f64构造后存回原f32模型；identity保原值和类型。
    /// 折线的近似误差按线性算子上界与控制点量化累加，不授予三维共面资格。
    pub fn spatial_affine_transformed(&self, map: Mat3<f64>) -> Result<Self, PCurveError> {
        self.validate()?;
        if [map.x_axis, map.y_axis, map.z_axis]
            .into_iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
            || map.x_axis.z != 0.0
            || map.y_axis.z != 0.0
            || map.z_axis.z != 1.0
        {
            return Err(PCurveError::InvalidParameterMap);
        }
        if map == Mat3::identity() {
            return Ok(self.clone());
        }
        let determinant = map.x_axis.x * map.y_axis.y - map.x_axis.y * map.y_axis.x;
        if !determinant.is_finite() || determinant == 0.0 {
            return Err(PCurveError::InvalidParameterMap);
        }
        let mut quantization = 0.0_f64;
        let mut apply = |value: [f32; 2], vector: bool| -> Result<[f32; 2], PCurveError> {
            let offset = if vector { XYZ::ZERO } else { map.z_axis };
            let exact =
                offset + map.x_axis * f64::from(value[0]) + map.y_axis * f64::from(value[1]);
            let stored = [exact.x as f32, exact.y as f32];
            if stored.into_iter().any(|x| !x.is_finite()) {
                return Err(PCurveError::NonFiniteData);
            }
            quantization = quantization
                .max((exact.x - f64::from(stored[0])).hypot(exact.y - f64::from(stored[1])));
            Ok(stored)
        };
        let output = match self {
            Self::Line { origin, direction } => Self::Line {
                origin: apply(*origin, false)?,
                direction: apply(*direction, true)?,
            },
            Self::CircularArc { center, radius } => Self::EllipseArc {
                center: apply(*center, false)?,
                axis_u: apply([*radius, 0.0], true)?,
                axis_v: apply([0.0, *radius], true)?,
            },
            Self::EllipseArc {
                center,
                axis_u,
                axis_v,
            } => Self::EllipseArc {
                center: apply(*center, false)?,
                axis_u: apply(*axis_u, true)?,
                axis_v: apply(*axis_v, true)?,
            },
            Self::Nurbs {
                degree,
                control_points,
                weights,
                knots,
            } => Self::Nurbs {
                degree: *degree,
                control_points: control_points
                    .iter()
                    .map(|point| apply(*point, false))
                    .collect::<Result<_, _>>()?,
                weights: weights.clone(),
                knots: knots.clone(),
            },
            Self::AdaptivePolyline {
                parameters,
                points,
                max_deviation,
            } => {
                let mapped = points
                    .iter()
                    .map(|point| apply(*point, false))
                    .collect::<Result<_, _>>()?;
                let norm = map
                    .x_axis
                    .x
                    .hypot(map.x_axis.y)
                    .hypot(map.y_axis.x.hypot(map.y_axis.y))
                    .next_up();
                let deviation =
                    ((f64::from(*max_deviation) * norm + quantization * 2.0) as f32).next_up();
                Self::AdaptivePolyline {
                    parameters: parameters.clone(),
                    points: mapped,
                    max_deviation: deviation,
                }
            }
        };
        output.validate()?;
        Ok(output)
    }
}

#[cfg(test)]
mod tests;
