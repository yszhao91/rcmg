//! 平面精确轮廓进入实体特征前的统一绕向规范化。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{TessellationOptions, tessellate_curve};

use crate::{ExactProfileEdge, ExactProfileLoop};

pub(crate) fn canonical_loop(
    profile: &ExactProfileLoop,
    is_outer: bool,
    plane_origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    tolerance: f32,
) -> Result<ExactProfileLoop, &'static str> {
    canonical_loop_with_boundary::<rcmg_mesh::MetricBoundary>(
        profile,
        is_outer,
        plane_origin,
        plane_u,
        plane_v,
        tolerance,
    )
}

pub(crate) fn canonical_loop_with_boundary<P: rcmg_mesh::PolygonBoundaryPolicy>(
    profile: &ExactProfileLoop,
    is_outer: bool,
    plane_origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    tolerance: f32,
) -> Result<ExactProfileLoop, &'static str> {
    Ok(ExactProfileLoop {
        source_name: profile.source_name.clone(),
        edges: canonical_edges_with_boundary::<P>(
            profile.edges.clone(),
            is_outer,
            plane_origin,
            plane_u,
            plane_v,
            tolerance,
        )?,
    })
}

#[cfg(test)]
pub(crate) fn canonical_edges(
    edges: Vec<ExactProfileEdge>,
    is_outer: bool,
    plane_origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    tolerance: f32,
) -> Result<Vec<ExactProfileEdge>, &'static str> {
    canonical_edges_with_boundary::<rcmg_mesh::MetricBoundary>(
        edges,
        is_outer,
        plane_origin,
        plane_u,
        plane_v,
        tolerance,
    )
}

pub(crate) fn canonical_edges_with_boundary<P: rcmg_mesh::PolygonBoundaryPolicy>(
    mut edges: Vec<ExactProfileEdge>,
    is_outer: bool,
    plane_origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    tolerance: f32,
) -> Result<Vec<ExactProfileEdge>, &'static str> {
    let positive = if P::CERTIFIED_F32 {
        line_boundary::sign(&edges, plane_origin, plane_u, plane_v, tolerance)? > 0
    } else {
        let area = projected_area(&edges, plane_origin, plane_u, plane_v, tolerance)?;
        if area.abs() <= f64::from(tolerance).powi(2) {
            return Err("精确轮廓投影面积退化");
        }
        area > 0.0
    };
    if positive != is_outer {
        edges = edges.into_iter().rev().map(reverse_edge).collect();
    }
    Ok(edges)
}

fn projected_area(
    edges: &[ExactProfileEdge],
    origin: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
    tolerance: f32,
) -> Result<f64, &'static str> {
    let extent = edges.iter().fold(1.0_f32, |extent, edge| {
        extent
            .max((edge.start - origin).length())
            .max((edge.end - origin).length())
    });
    // 绕向判定只需要稳定的面积符号，不能把制造级建模容差直接放大为数千段采样。
    // 曲线节点仍由统一采样器保留，尺度弦高负责限制圆弧和光滑段的成本。
    let options = TessellationOptions {
        chord_tolerance: tolerance.max(extent * 1.0e-4),
        max_curve_depth: 8,
    };
    let mut points = Vec::new();
    for edge in edges {
        let samples = tessellate_curve(&edge.curve, edge.parameter_range, options)
            .map_err(|_| "精确轮廓离散失败")?;
        points.extend(samples.into_iter().skip(usize::from(!points.is_empty())));
    }
    if points.len() > 2 && (points[0] - *points.last().unwrap_or(&points[0])).length() <= tolerance
    {
        points.pop();
    }
    if points.len() < 3 {
        return Err("精确轮廓采样点不足");
    }
    Ok((0..points.len())
        .map(|index| {
            let first = points[index] - origin;
            let second = points[(index + 1) % points.len()] - origin;
            let first_u = f64::from(first.dot(u));
            let first_v = f64::from(first.dot(v));
            let second_u = f64::from(second.dot(u));
            let second_v = f64::from(second.dot(v));
            first_u * second_v - second_u * first_v
        })
        .sum::<f64>()
        * 0.5)
}

fn reverse_edge(mut edge: ExactProfileEdge) -> ExactProfileEdge {
    core::mem::swap(&mut edge.start, &mut edge.end);
    core::mem::swap(&mut edge.parameter_range.0, &mut edge.parameter_range.1);
    edge
}

#[cfg(test)]
#[path = "exact_profile_orientation/line_precision_regression.rs"]
mod line_precision_regression;

mod line_boundary;

#[cfg(test)]
mod boundary_tests;
