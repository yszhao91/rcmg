//! 平面 B-Rep 面的精确 p-curve 生成。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, FaceId, ParametricCurve2D, evaluate_curve,
};

use crate::exact_numeric_tolerance::accumulated_tolerance_budget;

pub(crate) mod endpoint_anchor;
use endpoint_anchor::anchor_parameter_endpoints;
mod coordinates;
pub use coordinates::PlanarCoordinates;
pub(crate) use coordinates::PlanarFrameMap;

/// 平面 p-curve 生成错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarPCurveError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 平面框架退化、非有限或数值不可表示。
    InvalidFrame,
    /// 面或环引用失效。
    InvalidTopology,
    /// 三维边不位于目标平面。
    EdgeOffPlane,
    /// 三维边参数范围退化。
    InvalidParameterRange,
    /// 参数曲线端点与拓扑顶点超出修复预算。
    EndpointMismatch,
    /// 参数曲线端点锚定时达到自适应细分上限。
    SubdivisionLimit,
    /// 当前曲线类型不应作为平面封盖边。
    UnsupportedCurve,
}

impl fmt::Display for PlanarPCurveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "平面 p-curve 容差必须是有限正数",
            Self::InvalidFrame => "平面 p-curve 坐标框架退化、非有限或不可表示",
            Self::InvalidTopology => "平面 p-curve 面环拓扑引用失效",
            Self::EdgeOffPlane => "三维边不位于目标平面",
            Self::InvalidParameterRange => "三维边参数范围退化",
            Self::EndpointMismatch => "平面参数曲线端点与拓扑顶点超出修复预算",
            Self::SubdivisionLimit => "平面参数曲线端点锚定达到细分上限",
            Self::UnsupportedCurve => "平面封盖包含不支持的程序化曲线",
        };
        formatter.write_str(message)
    }
}

/// 为一个平面面及其全部外环、孔环生成精确 p-curve。
pub fn populate_planar_face_pcurves(
    topology: &mut BRepTopology,
    face_id: FaceId,
    origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    tolerance: f32,
) -> Result<(), PlanarPCurveError> {
    populate_planar_face_pcurves_with_boundary::<rcmg_mesh::MetricBoundary>(
        topology, face_id, origin, plane_u, plane_v, tolerance,
    )
}

/// 将平面上的三维曲线精确变换到平面的原生参数坐标，保留非单位基的尺度。
pub fn project_planar_curve(
    curve: &CurveGeometry,
    range: (f32, f32),
    plane: rcmg_surface::PlaneSurface<f32>,
    tolerance: f32,
) -> Result<ParametricCurve2D, PlanarPCurveError> {
    PlanarCoordinates::try_new(plane, tolerance)?.project_curve(curve, range)
}

fn project_curve(
    curve: &CurveGeometry,
    range: (f32, f32),
    origin: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
    normal: XYZ<f32>,
    tolerance: f32,
) -> Result<ParametricCurve2D, PlanarPCurveError> {
    match curve {
        CurveGeometry::Line { .. } => {
            let start = evaluate_curve(curve, range.0);
            let end = evaluate_curve(curve, range.1);
            ensure_on_plane(&[start, end], origin, normal, tolerance)?;
            Ok(parameter_line(
                project(start, origin, u, v),
                project(end, origin, u, v),
                range,
            ))
        }
        CurveGeometry::Arc { center, radius, .. } => {
            let axis_u = XYZ::new(*radius, 0.0, 0.0);
            let axis_v = XYZ::new(0.0, *radius, 0.0);
            ensure_on_plane(
                &[*center, *center + axis_u, *center + axis_v],
                origin,
                normal,
                tolerance,
            )?;
            Ok(ParametricCurve2D::EllipseArc {
                center: project(*center, origin, u, v),
                axis_u: vector_coordinates(axis_u, u, v),
                axis_v: vector_coordinates(axis_v, u, v),
            })
        }
        CurveGeometry::CircularArc {
            center,
            normal: curve_normal,
            reference_direction,
            radius,
            ..
        } => {
            let first = normalized(*reference_direction, tolerance)? * *radius;
            let second =
                normalized(cross(*curve_normal, *reference_direction), tolerance)? * *radius;
            ensure_on_plane(
                &[*center, *center + first, *center + second],
                origin,
                normal,
                tolerance,
            )?;
            Ok(ParametricCurve2D::EllipseArc {
                center: project(*center, origin, u, v),
                axis_u: vector_coordinates(first, u, v),
                axis_v: vector_coordinates(second, u, v),
            })
        }
        CurveGeometry::Nurbs(curve) => {
            ensure_on_plane(curve.control_points(), origin, normal, tolerance)?;
            Ok(ParametricCurve2D::Nurbs {
                degree: curve.degree(),
                control_points: curve
                    .control_points()
                    .iter()
                    .map(|point| project(*point, origin, u, v))
                    .collect(),
                weights: curve.weights().to_vec(),
                knots: curve.knots().to_vec(),
            })
        }
        CurveGeometry::SweepRail { .. } | CurveGeometry::LoftRail { .. } => {
            Err(PlanarPCurveError::UnsupportedCurve)
        }
    }
}

fn parameter_line(start: [f32; 2], end: [f32; 2], range: (f32, f32)) -> ParametricCurve2D {
    let inverse = 1.0 / (range.1 - range.0);
    let direction = [(end[0] - start[0]) * inverse, (end[1] - start[1]) * inverse];
    ParametricCurve2D::Line {
        origin: [
            start[0] - direction[0] * range.0,
            start[1] - direction[1] * range.0,
        ],
        direction,
    }
}

fn ensure_on_plane(
    points: &[XYZ<f32>],
    origin: XYZ<f32>,
    normal: XYZ<f32>,
    tolerance: f32,
) -> Result<(), PlanarPCurveError> {
    for point in points {
        let residual = dot(*point - origin, normal).abs();
        let budget = accumulated_tolerance_budget(0.0, tolerance, *point, origin)
            .ok_or(PlanarPCurveError::EdgeOffPlane)?;
        if !residual.is_finite() || residual > budget {
            return Err(PlanarPCurveError::EdgeOffPlane);
        }
    }
    Ok(())
}

fn project(point: XYZ<f32>, origin: XYZ<f32>, u: XYZ<f32>, v: XYZ<f32>) -> [f32; 2] {
    vector_coordinates(point - origin, u, v)
}

fn vector_coordinates(value: XYZ<f32>, u: XYZ<f32>, v: XYZ<f32>) -> [f32; 2] {
    [dot(value, u), dot(value, v)]
}

fn normalized(value: XYZ<f32>, tolerance: f32) -> Result<XYZ<f32>, PlanarPCurveError> {
    let length = dot(value, value).sqrt();
    if length <= tolerance || !length.is_finite() {
        Err(PlanarPCurveError::InvalidFrame)
    } else {
        Ok(value / length)
    }
}

fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

#[cfg(test)]
mod tests;

mod populate;
pub(crate) use populate::{certify_parameter_range, populate_planar_face_pcurves_with_boundary};
