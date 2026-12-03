//! B-Rep 二维参数曲线验证与求值。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use crate::ParametricCurve2D;

pub(crate) mod periodic;
pub use periodic::parameter_intervals as periodic_parameter_intervals;
mod reparameterization;

#[cfg(test)]
mod tests;

/// 参数曲线数据错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PCurveError {
    /// 输入包含非有限值。
    NonFiniteData,
    /// 圆或椭圆半轴退化。
    DegenerateAxis,
    /// NURBS 次数、控制点、权重或节点数量不匹配。
    InvalidNurbsLayout,
    /// NURBS 节点向量不是非递减序列。
    InvalidKnotVector,
    /// 参数位于曲线原生参数域之外。
    ParameterOutOfDomain,
    /// 有理齐次权重退化。
    DegenerateWeight,
    /// 参数映射退化，或无法在误差预算内生成等价参数曲线。
    InvalidParameterMap,
}

impl fmt::Display for PCurveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::NonFiniteData => "参数曲线包含非有限值",
            Self::DegenerateAxis => "参数曲线半径或半轴退化",
            Self::InvalidNurbsLayout => "NURBS 参数曲线数据布局无效",
            Self::InvalidKnotVector => "NURBS 参数曲线节点向量无效",
            Self::ParameterOutOfDomain => "参数超出参数曲线原生定义域",
            Self::DegenerateWeight => "NURBS 参数曲线齐次权重退化",
            Self::InvalidParameterMap => "参数曲线重参数化映射无效",
        };
        formatter.write_str(message)
    }
}

impl ParametricCurve2D {
    /// 返回具有有限原生定义域的参数范围；解析直线和圆锥曲线返回 `None`。
    pub fn native_parameter_range(&self) -> Option<(f32, f32)> {
        match self {
            Self::Nurbs { degree, knots, .. } if knots.len() > degree * 2 + 1 => {
                Some((knots[*degree], knots[knots.len() - degree - 1]))
            }
            Self::AdaptivePolyline { parameters, .. } if parameters.len() >= 2 => {
                Some((parameters[0], parameters[parameters.len() - 1]))
            }
            _ => None,
        }
    }

    /// 验证参数曲线的结构与有限值。
    pub fn validate(&self) -> Result<(), PCurveError> {
        match self {
            Self::Line { origin, direction } => {
                finite_points(&[*origin, *direction])?;
                // 参数方向只要求有限且非零；无量纲EPS/平方下溢不能定义几何长度。
                // 具体trim、Surface度量及可表示性仍由原几何消费者认证。
                if direction[0] == 0.0 && direction[1] == 0.0 {
                    return Err(PCurveError::DegenerateAxis);
                }
            }
            Self::CircularArc { center, radius } => {
                finite_points(&[*center])?;
                if !radius.is_finite() || *radius <= 0.0 {
                    return Err(PCurveError::DegenerateAxis);
                }
            }
            Self::EllipseArc {
                center,
                axis_u,
                axis_v,
            } => {
                finite_points(&[*center, *axis_u, *axis_v])?;
                if length_squared(*axis_u) <= f32::EPSILON
                    || length_squared(*axis_v) <= f32::EPSILON
                {
                    return Err(PCurveError::DegenerateAxis);
                }
            }
            Self::Nurbs {
                degree,
                control_points,
                weights,
                knots,
            } => {
                finite_points(control_points)?;
                if control_points.len() <= *degree
                    || weights.len() != control_points.len()
                    || knots.len() != control_points.len() + degree + 1
                    || weights.iter().any(|weight| !weight.is_finite())
                {
                    return Err(PCurveError::InvalidNurbsLayout);
                }
                if knots.iter().any(|knot| !knot.is_finite())
                    || knots.windows(2).any(|pair| pair[0] > pair[1])
                {
                    return Err(PCurveError::InvalidKnotVector);
                }
            }
            Self::AdaptivePolyline {
                parameters,
                points,
                max_deviation,
            } => {
                finite_points(points)?;
                if parameters.len() != points.len()
                    || parameters.len() < 2
                    || parameters.iter().any(|value| !value.is_finite())
                    || !max_deviation.is_finite()
                    || *max_deviation <= 0.0
                {
                    return Err(PCurveError::InvalidNurbsLayout);
                }
                let direction = (parameters[1] - parameters[0]).signum();
                if direction == 0.0
                    || parameters
                        .windows(2)
                        .any(|pair| (pair[1] - pair[0]).signum() != direction)
                {
                    return Err(PCurveError::InvalidKnotVector);
                }
            }
        }
        Ok(())
    }

    /// 在原生参数处求值。
    pub fn evaluate(&self, parameter: f32) -> Result<[f32; 2], PCurveError> {
        self.validate()?;
        if !parameter.is_finite() {
            return Err(PCurveError::NonFiniteData);
        }
        match self {
            Self::Line { origin, direction } => Ok([
                origin[0] + direction[0] * parameter,
                origin[1] + direction[1] * parameter,
            ]),
            Self::CircularArc { center, radius } => {
                let angle = periodic::parameter(parameter);
                Ok([
                    center[0] + radius * angle.cos(),
                    center[1] + radius * angle.sin(),
                ])
            }
            Self::EllipseArc {
                center,
                axis_u,
                axis_v,
            } => {
                let angle = periodic::parameter(parameter);
                Ok([
                    center[0] + axis_u[0] * angle.cos() + axis_v[0] * angle.sin(),
                    center[1] + axis_u[1] * angle.cos() + axis_v[1] * angle.sin(),
                ])
            }
            Self::Nurbs {
                degree,
                control_points,
                weights,
                knots,
            } => evaluate_nurbs(*degree, control_points, weights, knots, parameter),
            Self::AdaptivePolyline {
                parameters, points, ..
            } => evaluate_polyline(parameters, points, parameter),
        }
    }
}

fn evaluate_polyline(
    parameters: &[f32],
    points: &[[f32; 2]],
    parameter: f32,
) -> Result<[f32; 2], PCurveError> {
    let ascending = parameters[1] > parameters[0];
    let parameter =
        snap_parameter_to_domain(parameter, parameters[0], parameters[parameters.len() - 1])
            .ok_or(PCurveError::ParameterOutOfDomain)?;
    let inside = if ascending {
        parameter >= parameters[0] && parameter <= parameters[parameters.len() - 1]
    } else {
        parameter <= parameters[0] && parameter >= parameters[parameters.len() - 1]
    };
    if !inside {
        return Err(PCurveError::ParameterOutOfDomain);
    }
    let index = parameters
        .windows(2)
        .position(|pair| {
            if ascending {
                parameter >= pair[0] && parameter <= pair[1]
            } else {
                parameter <= pair[0] && parameter >= pair[1]
            }
        })
        .unwrap_or(parameters.len() - 2);
    let fraction = (parameter - parameters[index]) / (parameters[index + 1] - parameters[index]);
    Ok([
        points[index][0] + (points[index + 1][0] - points[index][0]) * fraction,
        points[index][1] + (points[index + 1][1] - points[index][1]) * fraction,
    ])
}

fn evaluate_nurbs(
    degree: usize,
    control_points: &[[f32; 2]],
    weights: &[f32],
    knots: &[f32],
    parameter: f32,
) -> Result<[f32; 2], PCurveError> {
    let last_control = control_points.len() - 1;
    let domain_start = knots[degree];
    let domain_end = knots[last_control + 1];
    let parameter = snap_parameter_to_domain(parameter, domain_start, domain_end)
        .ok_or(PCurveError::ParameterOutOfDomain)?;
    let span = if parameter == domain_end {
        last_control
    } else {
        (degree..=last_control)
            .find(|index| parameter >= knots[*index] && parameter < knots[*index + 1])
            .ok_or(PCurveError::ParameterOutOfDomain)?
    };
    let mut values = (0..=degree)
        .map(|index| {
            let control_index = span - degree + index;
            let weight = weights[control_index];
            [
                control_points[control_index][0] * weight,
                control_points[control_index][1] * weight,
                weight,
            ]
        })
        .collect::<Vec<_>>();
    for level in 1..=degree {
        for index in (level..=degree).rev() {
            let control_index = span - degree + index;
            let denominator = knots[control_index + degree + 1 - level] - knots[control_index];
            let alpha = if denominator.abs() <= f32::EPSILON {
                0.0
            } else {
                (parameter - knots[control_index]) / denominator
            };
            let previous = values[index - 1];
            let current = values[index];
            for (component, value) in values[index].iter_mut().enumerate() {
                *value = previous[component] * (1.0 - alpha) + current[component] * alpha;
            }
        }
    }
    let value = values[degree];
    if value[2].abs() <= f32::EPSILON {
        return Err(PCurveError::DegenerateWeight);
    }
    Ok([value[0] / value[2], value[1] / value[2]])
}

fn snap_parameter_to_domain(parameter: f32, first: f32, second: f32) -> Option<f32> {
    let minimum = first.min(second);
    let maximum = first.max(second);
    if parameter >= minimum && parameter <= maximum {
        return Some(parameter);
    }
    let endpoint = if parameter < minimum {
        minimum
    } else {
        maximum
    };
    let ulp_budget = parameter.abs().max(endpoint.abs()).max(1.0) * f32::EPSILON * 4.0;
    ((parameter - endpoint).abs() <= ulp_budget).then_some(endpoint)
}

fn finite_points(points: &[[f32; 2]]) -> Result<(), PCurveError> {
    if points
        .iter()
        .all(|point| point[0].is_finite() && point[1].is_finite())
    {
        Ok(())
    } else {
        Err(PCurveError::NonFiniteData)
    }
}

fn length_squared(value: [f32; 2]) -> f32 {
    value[0] * value[0] + value[1] * value[1]
}
