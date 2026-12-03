//! 支撑面切触点在两张修剪面域中的严格过滤。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, ParameterFaceLocation, TessellatedParameterFace};

use crate::{
    ExactAnalyticSurface, ExactFacePairIntersectionError, ExactIntersectionTrimError,
    ExactSurfaceParameterError,
};

/// 单张有限面的切触过滤上下文。
pub(crate) struct FaceContactFilterTarget<'a> {
    pub topology: &'a BRepTopology,
    pub face: FaceId,
    pub surface: ExactAnalyticSurface,
    pub domain: &'a TessellatedParameterFace,
}

/// 只保留同时位于两张有限修剪面上的支撑面切触点。
pub(crate) fn filter_contact_points(
    points: Vec<XYZ<f32>>,
    first: FaceContactFilterTarget<'_>,
    second: FaceContactFilterTarget<'_>,
    tolerance: f32,
) -> Result<Vec<XYZ<f32>>, ExactFacePairIntersectionError> {
    points
        .into_iter()
        .filter_map(|point| {
            match point_on_face(
                point,
                first.topology,
                first.face,
                first.surface,
                first.domain,
                tolerance,
            )
            .and_then(|first_contains| {
                if !first_contains {
                    Ok(false)
                } else {
                    point_on_face(
                        point,
                        second.topology,
                        second.face,
                        second.surface,
                        second.domain,
                        tolerance,
                    )
                }
            }) {
                Ok(true) => Some(Ok(point)),
                Ok(false) => None,
                Err(error) => Some(Err(error)),
            }
        })
        .collect()
}

fn point_on_face(
    point: XYZ<f32>,
    topology: &BRepTopology,
    face_id: FaceId,
    surface: ExactAnalyticSurface,
    domain: &TessellatedParameterFace,
    tolerance: f32,
) -> Result<bool, ExactFacePairIntersectionError> {
    match surface.project(point, tolerance) {
        Ok(uv) => {
            Ok(domain.classify_periodic(uv, surface.u_period()) != ParameterFaceLocation::Outside)
        }
        Err(ExactSurfaceParameterError::ParameterSingularity) => {
            Ok(face_boundary_vertices(topology, face_id)?
                .into_iter()
                .any(|vertex| (vertex - point).length() <= tolerance))
        }
        Err(error) => Err(ExactFacePairIntersectionError::Trim(
            ExactIntersectionTrimError::Projection(error),
        )),
    }
}

fn face_boundary_vertices(
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<Vec<XYZ<f32>>, ExactFacePairIntersectionError> {
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(ExactFacePairIntersectionError::InvalidInput)?;
    let mut points = Vec::new();
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        let loop_item = topology
            .loops
            .get(loop_id.0)
            .ok_or(ExactFacePairIntersectionError::InvalidInput)?;
        for occurrence in &loop_item.edges {
            let edge = topology
                .edges
                .get(occurrence.edge_id.0)
                .ok_or(ExactFacePairIntersectionError::InvalidInput)?;
            for vertex_id in [edge.start_vertex, edge.end_vertex] {
                let vertex = topology
                    .vertices
                    .get(vertex_id.0)
                    .ok_or(ExactFacePairIntersectionError::InvalidInput)?;
                if points.iter().all(|point: &XYZ<f32>| *point != vertex.point) {
                    points.push(vertex.point);
                }
            }
        }
    }
    Ok(points)
}
