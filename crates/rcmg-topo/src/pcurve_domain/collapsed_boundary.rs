//! 已声明退化边界到平面材料域的适配；消费前序证书，不重新授予几何退化资格。
use super::{ExactParameterLoop, PCurveDomainError, tessellation::curve_error};
use crate::{BRepTopology, FaceId, LoopId, OrientedEdge, SurfaceGeometry, VertexId};

/// 只消费原degenerate标记和同一VertexId；不按坐标/面积/世界阈值猜测。
pub(crate) fn declared_point_anchor(
    topology: &BRepTopology,
    boundary: &[OrientedEdge],
) -> Result<Option<VertexId>, PCurveDomainError> {
    let first = boundary.first().ok_or(PCurveDomainError::InvalidTopology)?;
    let anchor = topology
        .get_edge(first.edge_id)
        .ok_or(PCurveDomainError::InvalidTopology)?
        .start_vertex;
    let mut collapsed = true;
    for occurrence in boundary {
        let edge = topology
            .get_edge(occurrence.edge_id)
            .ok_or(PCurveDomainError::InvalidTopology)?;
        for vertex in [edge.start_vertex, edge.end_vertex] {
            let point = topology
                .get_vertex(vertex)
                .ok_or(PCurveDomainError::InvalidTopology)?;
            if [point.point.x, point.point.y, point.point.z, point.tolerance]
                .into_iter()
                .any(|v| !v.is_finite())
                || point.tolerance < 0.0
            {
                return Err(PCurveDomainError::InvalidTopology);
            }
        }
        if !edge.parameter_range.0.is_finite() || !edge.parameter_range.1.is_finite() {
            return Err(PCurveDomainError::InvalidTopology);
        }
        collapsed &= edge.degenerate && edge.start_vertex == anchor && edge.end_vertex == anchor;
    }
    Ok(collapsed.then_some(anchor))
}

/// 退化边界仍保留完整原生数据验证，缺失/损坏pcurve不能因不贡献面积而被吞掉。
pub(crate) fn validate_parameters(boundary: &ExactParameterLoop) -> Result<(), PCurveDomainError> {
    for segment in &boundary.segments {
        for parameter in [segment.parameter_range.0, segment.parameter_range.1] {
            let point = segment
                .curve
                .evaluate(parameter)
                .map_err(|error| curve_error(segment, parameter, error))?;
            if point.into_iter().any(|value| !value.is_finite()) {
                return Err(curve_error(
                    segment,
                    parameter,
                    crate::PCurveError::NonFiniteData,
                ));
            }
        }
    }
    Ok(())
}

/// 仅平面单射参数化可排除已有点边界的面积贡献；曲面极点/周期缝保持原合同。
pub(crate) fn planar_loop_anchor(
    topology: &BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
) -> Result<Option<VertexId>, PCurveDomainError> {
    let face = topology
        .get_face(face_id)
        .ok_or(PCurveDomainError::InvalidTopology)?;
    if !matches!(face.surface, SurfaceGeometry::Plane(_)) {
        return Ok(None);
    }
    let boundary = topology
        .get_loop(loop_id)
        .ok_or(PCurveDomainError::InvalidTopology)?;
    let anchor = declared_point_anchor(topology, &boundary.edges)?;
    if anchor.is_some() {
        validate_parameters(&super::topology::collect_loop(topology, face_id, loop_id)?)?;
    }
    Ok(anchor)
}
