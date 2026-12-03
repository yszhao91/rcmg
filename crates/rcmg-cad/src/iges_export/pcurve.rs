//! B-Rep 权威二维参数曲线到 IGES 曲线实体的精确写入。

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use rcmg_topo::{BRepPCurve, ParametricCurve2D};

use super::IgesExportError;
use super::writer::{IgesWriter, boolean, integer, number};

pub(super) fn pcurve(
    writer: &mut IgesWriter,
    value: &BRepPCurve,
) -> Result<i32, IgesExportError> {
    value.curve.validate().map_err(|error| {
        IgesExportError::InvalidInput(format!("pcurve 无效: {error}"))
    })?;
    let range = value.parameter_range;
    match &value.curve {
        ParametricCurve2D::Line { .. } => {
            let first = evaluate(value, range.0)?;
            let last = evaluate(value, range.1)?;
            Ok(writer.add(110, 0, None, "PCURVE", vec![
                number(first[0]), number(first[1]), "0.0".into(),
                number(last[0]), number(last[1]), "0.0".into(),
            ]))
        }
        ParametricCurve2D::CircularArc { center, .. } => {
            let first = evaluate(value, range.0)?;
            let last = evaluate(value, range.1)?;
            Ok(writer.add(100, 0, None, "PCURVE", vec![
                "0.0".into(), number(center[0]), number(center[1]),
                number(first[0]), number(first[1]), number(last[0]), number(last[1]),
            ]))
        }
        ParametricCurve2D::EllipseArc { center, axis_u, axis_v } => {
            let first = evaluate(value, range.0)?;
            let last = evaluate(value, range.1)?;
            let coefficients = ellipse_coefficients(*center, *axis_u, *axis_v)?;
            let mut values = coefficients.into_iter().map(number).collect::<Vec<_>>();
            values.extend([
                "0.0".into(), number(first[0]), number(first[1]),
                number(last[0]), number(last[1]),
            ]);
            Ok(writer.add(104, 1, None, "PCURVE", values))
        }
        ParametricCurve2D::Nurbs { degree, control_points, weights, knots } => {
            nurbs(writer, *degree, control_points, weights, knots, range)
        }
        ParametricCurve2D::AdaptivePolyline { parameters, points, .. } => {
            let ascending = parameters[1] > parameters[0];
            let (parameters, points) = if ascending {
                (parameters.clone(), points.clone())
            } else {
                (parameters.iter().rev().copied().collect(), points.iter().rev().copied().collect())
            };
            let mut knots = Vec::with_capacity(points.len() + 2);
            knots.push(parameters[0]); knots.push(parameters[0]);
            knots.extend(parameters.iter().skip(1).take(parameters.len().saturating_sub(2)).copied());
            knots.push(*parameters.last().unwrap_or(&parameters[0]));
            knots.push(*parameters.last().unwrap_or(&parameters[0]));
            let weights = alloc::vec![1.0; points.len()];
            nurbs(writer, 1, &points, &weights, &knots, range)
        }
    }
}

pub(super) fn isoparametric(value: &BRepPCurve) -> bool {
    match &value.curve {
        ParametricCurve2D::Line { direction, .. } =>
            direction[0].abs() <= 1.0e-7 || direction[1].abs() <= 1.0e-7,
        _ => false,
    }
}

fn nurbs(
    writer: &mut IgesWriter,
    degree: usize,
    points: &[[f32; 2]],
    weights: &[f32],
    knots: &[f32],
    range: (f32, f32),
) -> Result<i32, IgesExportError> {
    if points.len() <= degree || weights.len() != points.len()
        || knots.len() != points.len() + degree + 1
    {
        return Err(IgesExportError::InvalidInput("pcurve NURBS 布局无效".into()));
    }
    let polynomial = weights.iter().all(|weight| (*weight - 1.0).abs() <= 1.0e-6);
    let mut values = vec![
        integer(points.len() - 1), integer(degree), "1".into(), "0".into(),
        boolean(polynomial), "0".into(),
    ];
    values.extend(knots.iter().map(|value| number(*value)));
    values.extend(weights.iter().map(|value| number(*value)));
    values.extend(points.iter().flat_map(|point| [number(point[0]), number(point[1]), "0.0".into()]));
    values.extend([
        number(range.0.min(range.1)), number(range.0.max(range.1)),
        "0.0".into(), "0.0".into(), "1.0".into(),
    ]);
    Ok(writer.add(126, 0, None, "PCURVE", values))
}

fn evaluate(value: &BRepPCurve, parameter: f32) -> Result<[f32; 2], IgesExportError> {
    value.curve.evaluate(parameter)
        .map_err(|error| IgesExportError::InvalidInput(format!("pcurve 求值失败: {error}")))
}

fn ellipse_coefficients(
    center: [f32; 2],
    axis_u: [f32; 2],
    axis_v: [f32; 2],
) -> Result<[f32; 6], IgesExportError> {
    let determinant = axis_u[0] * axis_v[1] - axis_u[1] * axis_v[0];
    if !determinant.is_finite() || determinant.abs() <= 1.0e-12 {
        return Err(IgesExportError::InvalidInput("pcurve 椭圆半轴线性相关".into()));
    }
    let inverse = 1.0 / determinant;
    let inverse_matrix = [
        [axis_v[1] * inverse, -axis_v[0] * inverse],
        [-axis_u[1] * inverse, axis_u[0] * inverse],
    ];
    let q00 = inverse_matrix[0][0] * inverse_matrix[0][0]
        + inverse_matrix[1][0] * inverse_matrix[1][0];
    let q01 = inverse_matrix[0][0] * inverse_matrix[0][1]
        + inverse_matrix[1][0] * inverse_matrix[1][1];
    let q11 = inverse_matrix[0][1] * inverse_matrix[0][1]
        + inverse_matrix[1][1] * inverse_matrix[1][1];
    let d = -2.0 * (q00 * center[0] + q01 * center[1]);
    let e = -2.0 * (q01 * center[0] + q11 * center[1]);
    let f = center[0] * (q00 * center[0] + q01 * center[1])
        + center[1] * (q01 * center[0] + q11 * center[1]) - 1.0;
    Ok([q00, 2.0 * q01, q11, d, e, f])
}
