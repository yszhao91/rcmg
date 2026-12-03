//! 有理三角 Bé塞尔曲面的 canonical 三角域网格化。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_surface::{
    RationalTriangularBezierSurface, TriangularBezierBoundary, TriangularBezierBoundaryControlNet,
};

use crate::{BRepTopology, CurveGeometry, EdgeOrientation, FaceId, ParametricCurve2D};

use super::{TessellationError, TessellationOptions};

#[cfg(test)]
mod tests;

const DOMAIN_TOLERANCE: f32 = 1.0e-5;
const JACOBIAN_SINE_TOLERANCE: f32 = 1.0e-5;

pub(super) fn tessellate(
    topology: &BRepTopology,
    face_id: FaceId,
    surface: &RationalTriangularBezierSurface,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    validate_canonical_domain(topology, face_id, surface, options.chord_tolerance)?;
    let mut output = Vec::new();
    subdivide(
        surface,
        options.chord_tolerance,
        options.max_curve_depth,
        &mut output,
    )?;
    Ok(output)
}

fn validate_canonical_domain(
    topology: &BRepTopology,
    face_id: FaceId,
    surface: &RationalTriangularBezierSurface,
    spatial_tolerance: f32,
) -> Result<(), TessellationError> {
    let face = topology
        .get_face(face_id)
        .ok_or(TessellationError::InvalidTopology("三角曲面面不存在"))?;
    if !face.inner_loops.is_empty() {
        return Err(TessellationError::InvalidTrim(
            "canonical 三角曲面暂不接受孔环",
        ));
    }
    let loop_item = topology
        .get_loop(face.outer_loop)
        .ok_or(TessellationError::InvalidTopology("三角曲面外环不存在"))?;
    if loop_item.edges.len() != 3 {
        return Err(TessellationError::InvalidTrim(
            "canonical 三角曲面外环必须恰有三条边",
        ));
    }

    let mut boundary_seen = [false; 3];
    let mut oriented = Vec::with_capacity(3);
    for (edge_index, occurrence) in loop_item.edges.iter().enumerate() {
        let matches = topology
            .pcurves
            .iter()
            .filter(|item| {
                item.face_id == face_id
                    && item.loop_id == face.outer_loop
                    && item.edge_index == edge_index
                    && item.edge_id == occurrence.edge_id
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(TessellationError::InvalidTrim(
                "三角曲面每个面边出现位置必须恰有一条 PCurve",
            ));
        }
        let pcurve = matches[0];
        if !matches!(pcurve.curve, ParametricCurve2D::Line { .. }) {
            return Err(TessellationError::InvalidTrim(
                "canonical 三角域边界必须使用精确直线 PCurve",
            ));
        }
        let range = pcurve.parameter_range;
        let endpoints = [range.0, range.1]
            .map(|parameter| pcurve.curve.evaluate(parameter))
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| TessellationError::InvalidTrim("三角曲面 PCurve 无法求值"))?;
        let middle = pcurve
            .curve
            .evaluate((range.0 + range.1) * 0.5)
            .map_err(|_| TessellationError::InvalidTrim("三角曲面 PCurve 无法求值"))?;
        let boundary = boundary_kind(middle).ok_or(TessellationError::InvalidTrim(
            "PCurve 中点不在 canonical 三角域边界",
        ))?;
        if boundary_seen[boundary]
            || endpoints
                .iter()
                .any(|uv| !on_boundary(*uv, boundary, DOMAIN_TOLERANCE))
        {
            return Err(TessellationError::InvalidTrim(
                "三条 PCurve 必须分别完整覆盖三角域的三条不同边界",
            ));
        }
        boundary_seen[boundary] = true;
        certify_boundary_curve(
            topology,
            occurrence.edge_id,
            surface,
            canonical_boundary(boundary),
            [endpoints[0], endpoints[1]],
            range,
            spatial_tolerance,
        )?;
        let endpoints = [endpoints[0], endpoints[1]];
        oriented.push(match occurrence.orientation {
            EdgeOrientation::Forward => endpoints,
            EdgeOrientation::Reversed => [endpoints[1], endpoints[0]],
        });
    }
    for index in 0..3 {
        if distance(oriented[index][1], oriented[(index + 1) % 3][0]) > DOMAIN_TOLERANCE {
            return Err(TessellationError::InvalidTrim(
                "三角曲面 PCurve 外环方向不连续",
            ));
        }
    }
    let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    if corners.iter().any(|corner| {
        oriented
            .iter()
            .all(|edge| distance(edge[0], *corner) > DOMAIN_TOLERANCE)
    }) {
        return Err(TessellationError::InvalidTrim(
            "三角曲面 PCurve 外环没有覆盖全部 canonical 顶点",
        ));
    }
    Ok(())
}

fn certify_boundary_curve(
    topology: &BRepTopology,
    edge_id: crate::EdgeId,
    surface: &RationalTriangularBezierSurface,
    boundary: TriangularBezierBoundary,
    uv_endpoints: [[f32; 2]; 2],
    parameter_range: (f32, f32),
    tolerance: f32,
) -> Result<(), TessellationError> {
    let edge = topology
        .get_edge(edge_id)
        .ok_or(TessellationError::InvalidTopology("三角曲面边不存在"))?;
    if edge.parameter_range != parameter_range {
        return Err(TessellationError::InvalidTrim(
            "三角曲面 PCurve 与三维边参数范围不一致",
        ));
    }
    let CurveGeometry::Nurbs(curve) = &edge.curve else {
        return Err(TessellationError::InvalidTrim(
            "三角曲面边界必须是可认证的单段 clamped NURBS",
        ));
    };
    let expected = surface.boundary_control_net(boundary);
    let first = boundary_parameter(boundary, uv_endpoints[0]);
    let last = boundary_parameter(boundary, uv_endpoints[1]);
    let reversed = if close_scalar(first, 0.0) && close_scalar(last, 1.0) {
        false
    } else if close_scalar(first, 1.0) && close_scalar(last, 0.0) {
        true
    } else {
        return Err(TessellationError::InvalidTrim(
            "三角曲面 PCurve 没有完整覆盖 canonical 边界参数",
        ));
    };
    certify_clamped_bezier(curve, parameter_range, &expected, reversed, tolerance)
}

fn certify_clamped_bezier(
    curve: &rcmg_curve::NurbsCurve<f32>,
    range: (f32, f32),
    expected: &TriangularBezierBoundaryControlNet,
    reversed: bool,
    tolerance: f32,
) -> Result<(), TessellationError> {
    let degree = expected.degree();
    let knots = curve.knots();
    if curve.degree() != degree
        || curve.control_points().len() != degree + 1
        || knots.len() != 2 * (degree + 1)
        || !range.0.is_finite()
        || !range.1.is_finite()
        || range.1 <= range.0
    {
        return Err(TessellationError::InvalidTrim(
            "三角曲面边界不是同次数单段 clamped Bezier",
        ));
    }
    let knot_tolerance = 1.0e-6 * range.0.abs().max(range.1.abs()).max(1.0);
    if knots[..=degree]
        .iter()
        .any(|knot| (*knot - range.0).abs() > knot_tolerance)
        || knots[degree + 1..]
            .iter()
            .any(|knot| (*knot - range.1).abs() > knot_tolerance)
    {
        return Err(TessellationError::InvalidTrim(
            "三角曲面边界 NURBS 含多个 knot span 或端节点未夹持",
        ));
    }
    let order = |index: usize| if reversed { degree - index } else { index };
    let actual_weights = curve.weights();
    let expected_weights = expected.weights();
    let actual_scale = actual_weights[order(0)];
    let expected_scale = expected_weights[0];
    if !actual_scale.is_finite()
        || actual_scale <= 0.0
        || actual_weights
            .iter()
            .any(|weight| !weight.is_finite() || *weight <= 0.0)
    {
        return Err(TessellationError::InvalidTrim(
            "三角曲面边界 NURBS 权重必须有限且严格为正",
        ));
    }
    for index in 0..=degree {
        if (curve.control_points()[order(index)] - expected.control_points()[index]).length()
            > tolerance.max(1.0e-6)
            || (actual_weights[order(index)] / actual_scale
                - expected_weights[index] / expected_scale)
                .abs()
                > 1.0e-5
        {
            return Err(TessellationError::InvalidTrim(
                "三角曲面边界 NURBS 控制网、权重或方向与权威边界不等价",
            ));
        }
    }
    Ok(())
}

fn subdivide(
    surface: &RationalTriangularBezierSurface,
    tolerance: f32,
    depth: usize,
    output: &mut Vec<[XYZ<f32>; 3]>,
) -> Result<(), TessellationError> {
    let flatness = surface.conservative_flatness_bound();
    let jacobian = surface.local_jacobian_certificate();
    let points = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]
        .map(|uv| evaluate(surface, uv))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    if flatness.is_ok_and(|value| value.chord_bound <= tolerance)
        && jacobian.is_ok_and(|value| value.is_regular(JACOBIAN_SINE_TOLERANCE))
    {
        output.push([points[0], points[1], points[2]]);
        return Ok(());
    }
    if depth == 0 {
        return Err(TessellationError::InvalidTrim(
            "三角曲面在递归预算内未同时证明弦高误差与局部 Jacobian 正则性",
        ));
    }
    let children = surface
        .quarter_subdivision()
        .map_err(|_| TessellationError::InvalidTrim("三角曲面局部子网细分失败"))?;
    for child in children {
        subdivide(&child, tolerance, depth - 1, output)?;
    }
    Ok(())
}

fn evaluate(
    surface: &RationalTriangularBezierSurface,
    uv: [f32; 2],
) -> Result<XYZ<f32>, TessellationError> {
    surface
        .evaluate(uv[0], uv[1])
        .map_err(|_| TessellationError::InvalidTrim("三角曲面参数求值失败"))
}

fn boundary_kind(point: [f32; 2]) -> Option<usize> {
    (point[1].abs() <= DOMAIN_TOLERANCE)
        .then_some(0)
        .or_else(|| ((point[0] + point[1] - 1.0).abs() <= DOMAIN_TOLERANCE).then_some(1))
        .or_else(|| (point[0].abs() <= DOMAIN_TOLERANCE).then_some(2))
}

fn canonical_boundary(index: usize) -> TriangularBezierBoundary {
    match index {
        0 => TriangularBezierBoundary::VZero,
        1 => TriangularBezierBoundary::WZero,
        _ => TriangularBezierBoundary::UZero,
    }
}

fn boundary_parameter(boundary: TriangularBezierBoundary, point: [f32; 2]) -> f32 {
    match boundary {
        TriangularBezierBoundary::UZero => point[1],
        TriangularBezierBoundary::VZero | TriangularBezierBoundary::WZero => point[0],
    }
}

fn close_scalar(first: f32, second: f32) -> bool {
    (first - second).abs() <= DOMAIN_TOLERANCE
}

fn on_boundary(point: [f32; 2], boundary: usize, tolerance: f32) -> bool {
    point[0] >= -tolerance
        && point[1] >= -tolerance
        && point[0] + point[1] <= 1.0 + tolerance
        && match boundary {
            0 => point[1].abs() <= tolerance,
            1 => (point[0] + point[1] - 1.0).abs() <= tolerance,
            _ => point[0].abs() <= tolerance,
        }
}

fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    ((first[0] - second[0]).powi(2) + (first[1] - second[1]).powi(2)).sqrt()
}
