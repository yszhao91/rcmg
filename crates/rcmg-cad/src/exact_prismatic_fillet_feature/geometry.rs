//! 直棱柱圆角的局部几何分析与半径域验证。

extern crate alloc;

use alloc::{format, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceId, SurfaceGeometry};

use crate::{ExactFeatureError, ExactPlane};

use super::{adjacent_faces, kernel, kernel_display};

pub(super) struct FilletGeometry {
    pub(super) axis: XYZ<f32>,
    pub(super) center_origin: XYZ<f32>,
    pub(super) interior_angle: f32,
    pub(super) source_start: XYZ<f32>,
    pub(super) source_end: XYZ<f32>,
    pub(super) first_inward: XYZ<f32>,
    pub(super) second_inward: XYZ<f32>,
    pub(super) bisector: XYZ<f32>,
}

pub(super) fn validate_radius_clearance(
    topology: &BRepTopology,
    edge_id: EdgeId,
    geometry: &FilletGeometry,
    radius: f32,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    let tangent_distance = radius / (geometry.interior_angle * 0.5).tan();
    let adjacent = adjacent_faces(topology, edge_id);
    let clearances = [
        face_inward_clearance(
            topology,
            adjacent[0],
            edge_id,
            geometry.source_start,
            geometry.first_inward,
            tolerance,
        )?,
        face_inward_clearance(
            topology,
            adjacent[1],
            edge_id,
            geometry.source_start,
            geometry.second_inward,
            tolerance,
        )?,
    ];
    let available = clearances[0].min(clearances[1]);
    if !tangent_distance.is_finite() || tangent_distance >= available - tolerance {
        return Err(kernel(
            "FILLET_RADIUS_LIMIT",
            &format!("圆角切距 {tangent_distance:.6} 超过相邻支撑面的局部可用距离 {available:.6}"),
        ));
    }
    Ok(())
}

fn face_inward_clearance(
    topology: &BRepTopology,
    face_id: FaceId,
    selected_edge: EdgeId,
    source: XYZ<f32>,
    inward: XYZ<f32>,
    tolerance: f32,
) -> Result<f32, ExactFeatureError> {
    directional_face_clearance(topology, face_id, selected_edge, source, inward, tolerance)
        .ok_or_else(|| {
            kernel(
                "FILLET_RADIUS_DOMAIN",
                "无法从相邻支撑面确定圆角局部可用距离",
            )
        })
}

fn directional_face_clearance(
    topology: &BRepTopology,
    face_id: FaceId,
    selected_edge: EdgeId,
    source: XYZ<f32>,
    inward: XYZ<f32>,
    tolerance: f32,
) -> Option<f32> {
    let face = topology.faces.get(face_id.0)?;
    let boundary = topology.loops.get(face.outer_loop.0)?;
    let mut clearance = f32::INFINITY;
    for oriented in &boundary.edges {
        if oriented.edge_id == selected_edge {
            continue;
        }
        let edge = topology.edges.get(oriented.edge_id.0)?;
        for vertex_id in [edge.start_vertex, edge.end_vertex] {
            let point = topology.vertices.get(vertex_id.0)?.point;
            let distance = (point - source).dot(inward);
            if distance > tolerance {
                clearance = clearance.min(distance);
            }
        }
    }
    clearance.is_finite().then_some(clearance)
}

pub(super) fn fillet_geometry(
    topology: &BRepTopology,
    edge_id: EdgeId,
    radius: f32,
    tolerance: f32,
) -> Result<FilletGeometry, ExactFeatureError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    if !matches!(edge.curve, CurveGeometry::Line { .. }) {
        return Err(kernel("FILLET_NON_LINEAR", "直棱柱圆角要求选择直线边"));
    }
    let start = topology
        .vertices
        .get(edge.start_vertex.0)
        .ok_or(ExactFeatureError::InvalidInput)?
        .point;
    let end = topology
        .vertices
        .get(edge.end_vertex.0)
        .ok_or(ExactFeatureError::InvalidInput)?
        .point;
    let axis = unit(end - start, tolerance, "FILLET_EDGE_LENGTH")?;
    let adjacent = adjacent_faces(topology, edge_id);
    if adjacent.len() != 2 {
        return Err(kernel("FILLET_NON_MANIFOLD", "圆角边必须恰好邻接两张面"));
    }
    let first = outward_plane_normal(topology, adjacent[0])?;
    let second = outward_plane_normal(topology, adjacent[1])?;
    let cosine = first.dot(second).clamp(-1.0, 1.0);
    let primary = (
        unit(first * cosine - second, tolerance, "FILLET_FACE_ANGLE")?,
        unit(second * cosine - first, tolerance, "FILLET_FACE_ANGLE")?,
    );
    let inverse = (-primary.0, -primary.1);
    let clearance = |directions: (XYZ<f32>, XYZ<f32>)| {
        let first = directional_face_clearance(
            topology,
            adjacent[0],
            edge_id,
            start,
            directions.0,
            tolerance,
        )?;
        let second = directional_face_clearance(
            topology,
            adjacent[1],
            edge_id,
            start,
            directions.1,
            tolerance,
        )?;
        Some(first.min(second))
    };
    // 外凸棱和内凹棱的支撑面法向公式只差整体符号。以有限面域中
    // 真正存在的正向余量选择分支，避免把内孔圆角错误地判为无可用域。
    let (first_inward, second_inward) = match (clearance(primary), clearance(inverse)) {
        (Some(primary_clearance), Some(inverse_clearance))
            if inverse_clearance > primary_clearance =>
        {
            inverse
        }
        (Some(_), _) => primary,
        (None, Some(_)) => inverse,
        (None, None) => {
            return Err(kernel(
                "FILLET_RADIUS_DOMAIN",
                "无法从相邻支撑面确定圆角内向分支",
            ));
        }
    };
    let interior_angle = first_inward.dot(second_inward).clamp(-1.0, 1.0).acos();
    if interior_angle <= tolerance || (core::f32::consts::PI - interior_angle) <= tolerance {
        return Err(kernel("FILLET_FACE_ANGLE", "圆角相邻面夹角退化"));
    }
    let bisector = unit(first_inward + second_inward, tolerance, "FILLET_BISECTOR")?;
    let center_origin = center_for_radius(start, bisector, interior_angle, radius);
    Ok(FilletGeometry {
        axis,
        center_origin,
        interior_angle,
        source_start: start,
        source_end: end,
        first_inward,
        second_inward,
        bisector,
    })
}

pub(super) fn outward_plane_normal(
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<XYZ<f32>, ExactFeatureError> {
    let face = &topology.faces[face_id.0];
    let normal = match &face.surface {
        SurfaceGeometry::Plane(plane) => plane.u_axis.cross(plane.v_axis),
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Line { start, end },
            direction,
        } => {
            let support_normal = (*end - *start).cross(*direction);
            oriented_loop_normal(topology, face_id).unwrap_or(support_normal)
        }
        _ => {
            return Err(kernel(
                "FILLET_NON_PLANAR",
                "直棱柱圆角要求所选边的局部相邻面与端面为平面",
            ));
        }
    };
    if normal.length() <= f32::EPSILON {
        return Err(kernel("FILLET_FACE_PLANE", "圆角局部平面标架退化"));
    }
    let normal = normal.normalize();
    Ok(match face.orientation {
        rcmg_topo::FaceOrientation::Forward => normal,
        rcmg_topo::FaceOrientation::Reversed => -normal,
    })
}

fn oriented_loop_normal(topology: &BRepTopology, face_id: FaceId) -> Option<XYZ<f32>> {
    let loop_id = topology.faces.get(face_id.0)?.outer_loop;
    let loop_item = topology.loops.get(loop_id.0)?;
    let points = loop_item
        .edges
        .iter()
        .map(|occurrence| {
            let edge = topology.edges.get(occurrence.edge_id.0)?;
            let vertex = match occurrence.orientation {
                EdgeOrientation::Forward => edge.start_vertex,
                EdgeOrientation::Reversed => edge.end_vertex,
            };
            topology.vertices.get(vertex.0).map(|value| value.point)
        })
        .collect::<Option<Vec<_>>>()?;
    let origin = *points.first()?;
    let normal = (1..points.len().saturating_sub(1))
        .map(|index| (points[index] - origin).cross(points[index + 1] - origin))
        .fold(XYZ::ZERO, |sum, value| sum + value);
    (normal.length() > f32::EPSILON).then(|| normal.normalize())
}

pub(super) fn exact_face_plane(
    topology: &BRepTopology,
    face_id: FaceId,
    tolerance: f32,
) -> Result<ExactPlane, ExactFeatureError> {
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    let (origin, u_axis, v_axis) = match &face.surface {
        SurfaceGeometry::Plane(plane) => (plane.origin, plane.u_axis, plane.v_axis),
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Line { start, end },
            direction,
        } => (*start, *end - *start, *direction),
        _ => return Err(kernel("FILLET_END_NON_PLANAR", "圆角端面必须为平面几何")),
    };
    ExactPlane::from_frame(origin, u_axis, v_axis, tolerance)
        .map_err(|error| kernel_display("FILLET_END_PLANE", error))
}

fn unit(value: XYZ<f32>, tolerance: f32, code: &str) -> Result<XYZ<f32>, ExactFeatureError> {
    if value.length() <= tolerance {
        Err(kernel(code, "圆角方向退化"))
    } else {
        Ok(value.normalize())
    }
}

/// 同一圆角二面角、内向角平分线与站点半径的圆柱轴心；长度沿作者模型原单位。
/// 常半径几何、变半径内部站点及两端盖共用这一原公式，不能把首站轴心配给末站半径。
pub(super) fn center_for_radius(
    source: XYZ<f32>,
    bisector: XYZ<f32>,
    interior_angle: f32,
    radius: f32,
) -> XYZ<f32> {
    source + bisector * (radius / (interior_angle * 0.5).sin())
}
