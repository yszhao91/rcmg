//! 三维点到 B-Rep 边权威曲线的统一参数投影。

use core::fmt;
use rcmg_core::XYZ;

use crate::{BRepTopology, CurveGeometry, EdgeId, VertexId, evaluate_curve};

/// 边投影位置类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeProjectionLocation {
    /// 原边起点。
    StartVertex(VertexId),
    /// 原边终点。
    EndVertex(VertexId),
    /// 原边参数开区间内部。
    Interior,
}

/// 点到边的投影结果及残差证书。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeProjection {
    /// 被投影边。
    pub edge_id: EdgeId,
    /// 原生曲线参数。
    pub parameter: f32,
    /// 曲线上的投影点。
    pub point: XYZ<f32>,
    /// 输入点到投影点的三维距离。
    pub distance: f32,
    /// 投影位于端点还是边内部。
    pub location: EdgeProjectionLocation,
}

/// 通用边投影误差预算。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeProjectionOptions {
    /// 三维端点与残差容差。
    pub geometric_tolerance: f32,
    /// 一维参数收敛容差。
    pub parameter_tolerance: f32,
    /// 程序化曲线的初始全局分段数。
    pub initial_subdivisions: u16,
    /// 局部黄金分割最大迭代次数。
    pub max_iterations: u16,
}

impl Default for EdgeProjectionOptions {
    fn default() -> Self {
        Self {
            geometric_tolerance: 1.0e-6,
            parameter_tolerance: 1.0e-7,
            initial_subdivisions: 64,
            max_iterations: 80,
        }
    }
}

/// B-Rep 边投影错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeProjectionError {
    /// 选项或输入点无效。
    InvalidInput,
    /// 边引用失效或参数范围退化。
    InvalidEdge,
    /// 曲线求值得到非有限结果。
    NonFiniteEvaluation,
}

impl fmt::Display for EdgeProjectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("B-Rep 边投影输入无效"),
            Self::InvalidEdge => formatter.write_str("B-Rep 边投影引用失效或参数域退化"),
            Self::NonFiniteEvaluation => formatter.write_str("B-Rep 边投影曲线求值非有限"),
        }
    }
}

/// 将三维点投影到一条 B-Rep 边，并返回原生参数和残差。
pub fn project_point_to_brep_edge(
    topology: &BRepTopology,
    edge_id: EdgeId,
    target: XYZ<f32>,
    options: EdgeProjectionOptions,
) -> Result<EdgeProjection, EdgeProjectionError> {
    validate_input(target, options)?;
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(EdgeProjectionError::InvalidEdge)?;
    let range = edge.parameter_range;
    if !range.0.is_finite()
        || !range.1.is_finite()
        || (range.1 - range.0).abs() <= options.parameter_tolerance
    {
        return Err(EdgeProjectionError::InvalidEdge);
    }
    let parameter = match &edge.curve {
        CurveGeometry::Line { .. } => project_line(&edge.curve, range, target)?,
        CurveGeometry::Arc { center, .. } => {
            periodic_parameter((target.y - center.y).atan2(target.x - center.x), range)
        }
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            ..
        } => {
            let x = reference_direction.normalize();
            let y = normal.normalize().cross(x).normalize();
            let delta = target - *center;
            periodic_parameter(delta.dot(y).atan2(delta.dot(x)), range)
        }
        CurveGeometry::Nurbs(_)
        | CurveGeometry::SweepRail { .. }
        | CurveGeometry::LoftRail { .. } => numeric_parameter(&edge.curve, range, target, options)?,
    };
    let point = evaluate_curve(&edge.curve, parameter);
    if !finite(point) {
        return Err(EdgeProjectionError::NonFiniteEvaluation);
    }
    let start_point = topology
        .vertices
        .get(edge.start_vertex.0)
        .ok_or(EdgeProjectionError::InvalidEdge)?
        .point;
    let end_point = topology
        .vertices
        .get(edge.end_vertex.0)
        .ok_or(EdgeProjectionError::InvalidEdge)?
        .point;
    let start_distance = (target - start_point).length();
    let end_distance = (target - end_point).length();
    let location = if (parameter - range.0).abs() <= options.parameter_tolerance
        || start_distance <= options.geometric_tolerance
    {
        EdgeProjectionLocation::StartVertex(edge.start_vertex)
    } else if (parameter - range.1).abs() <= options.parameter_tolerance
        || end_distance <= options.geometric_tolerance
    {
        EdgeProjectionLocation::EndVertex(edge.end_vertex)
    } else {
        EdgeProjectionLocation::Interior
    };
    Ok(EdgeProjection {
        edge_id,
        parameter,
        point,
        distance: (point - target).length(),
        location,
    })
}

fn project_line(
    curve: &CurveGeometry,
    range: (f32, f32),
    target: XYZ<f32>,
) -> Result<f32, EdgeProjectionError> {
    let CurveGeometry::Line { start, end } = curve else {
        return Err(EdgeProjectionError::InvalidEdge);
    };
    // 直接求原生参数，再裁剪范围；对已切分边二次插值会叠加参数舍入误差。
    let direction = [
        end.x as f64 - start.x as f64,
        end.y as f64 - start.y as f64,
        end.z as f64 - start.z as f64,
    ];
    let delta = [
        target.x as f64 - start.x as f64,
        target.y as f64 - start.y as f64,
        target.z as f64 - start.z as f64,
    ];
    let length_squared = direction.iter().map(|value| value * value).sum::<f64>();
    if !length_squared.is_finite() || length_squared <= 0.0 {
        return Err(EdgeProjectionError::InvalidEdge);
    }
    let parameter = delta.iter().zip(direction).map(|(a, b)| a * b).sum::<f64>() / length_squared;
    Ok((parameter as f32).clamp(range.0.min(range.1), range.0.max(range.1)))
}

fn periodic_parameter(angle: f32, range: (f32, f32)) -> f32 {
    let center = (range.0 + range.1) * 0.5;
    let candidate =
        angle + ((center - angle) / core::f32::consts::TAU).round() * core::f32::consts::TAU;
    candidate.clamp(range.0.min(range.1), range.0.max(range.1))
}

fn numeric_parameter(
    curve: &CurveGeometry,
    range: (f32, f32),
    target: XYZ<f32>,
    options: EdgeProjectionOptions,
) -> Result<f32, EdgeProjectionError> {
    let count = usize::from(options.initial_subdivisions);
    let mut best_index = 0;
    let mut best_distance = f32::INFINITY;
    for index in 0..=count {
        let parameter = range.0 + (range.1 - range.0) * index as f32 / count as f32;
        let distance = squared_distance(curve, parameter, target)?;
        if distance < best_distance {
            best_distance = distance;
            best_index = index;
        }
    }
    let mut left =
        range.0 + (range.1 - range.0) * best_index.saturating_sub(1) as f32 / count as f32;
    let mut right =
        range.0 + (range.1 - range.0) * (best_index + 1).min(count) as f32 / count as f32;
    const RATIO: f32 = 0.618_034;
    let mut first = right - (right - left) * RATIO;
    let mut second = left + (right - left) * RATIO;
    let mut first_value = squared_distance(curve, first, target)?;
    let mut second_value = squared_distance(curve, second, target)?;
    for _ in 0..options.max_iterations {
        if (right - left).abs() <= options.parameter_tolerance {
            break;
        }
        if first_value <= second_value {
            right = second;
            second = first;
            second_value = first_value;
            first = right - (right - left) * RATIO;
            first_value = squared_distance(curve, first, target)?;
        } else {
            left = first;
            first = second;
            first_value = second_value;
            second = left + (right - left) * RATIO;
            second_value = squared_distance(curve, second, target)?;
        }
    }
    Ok((left + right) * 0.5)
}

fn squared_distance(
    curve: &CurveGeometry,
    parameter: f32,
    target: XYZ<f32>,
) -> Result<f32, EdgeProjectionError> {
    let point = evaluate_curve(curve, parameter);
    if !finite(point) {
        return Err(EdgeProjectionError::NonFiniteEvaluation);
    }
    Ok((point - target).dot(point - target))
}

fn validate_input(
    target: XYZ<f32>,
    options: EdgeProjectionOptions,
) -> Result<(), EdgeProjectionError> {
    if finite(target)
        && options.geometric_tolerance.is_finite()
        && options.geometric_tolerance > 0.0
        && options.parameter_tolerance.is_finite()
        && options.parameter_tolerance > 0.0
        && options.initial_subdivisions >= 4
        && options.max_iterations > 0
    {
        Ok(())
    } else {
        Err(EdgeProjectionError::InvalidInput)
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
