//! 原周期缝双端口的参数映射；保旧同Vertex两UV分支规则。
use crate::IntersectionMaterializeError;
use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, FaceId, ParametricCurve2D, VertexId};
/// 三维缝边顶点在参数域有两份身份；反向绕行应从上侧分支进入，不能落到负周期。
pub(super) fn ring_pcurve(
    topology: &BRepTopology,
    face_id: FaceId,
    vertex: VertexId,
    range: (f32, f32),
    sign: f32,
) -> Result<ParametricCurve2D, IntersectionMaterializeError> {
    let loop_id = topology.faces[face_id.0].outer_loop;
    let mut endpoints = Vec::new();
    for (index, occurrence) in topology.loops[loop_id.0].edges.iter().enumerate() {
        let edge = &topology.edges[occurrence.edge_id.0];
        let pcurve = topology
            .pcurve(face_id, loop_id, index)
            .ok_or(IntersectionMaterializeError::UnsupportedBoundaryTopology)?;
        for (endpoint, parameter) in [
            (edge.start_vertex, edge.parameter_range.0),
            (edge.end_vertex, edge.parameter_range.1),
        ] {
            if endpoint == vertex {
                endpoints.push(
                    pcurve
                        .curve
                        .evaluate(parameter)
                        .map_err(|_| IntersectionMaterializeError::Projection)?,
                );
            }
        }
    }
    let lower = endpoints
        .iter()
        .min_by(|a, b| a[0].total_cmp(&b[0]))
        .ok_or(IntersectionMaterializeError::UnsupportedBoundaryTopology)?;
    let upper = endpoints
        .iter()
        .max_by(|a, b| a[0].total_cmp(&b[0]))
        .ok_or(IntersectionMaterializeError::UnsupportedBoundaryTopology)?;
    if upper[0] <= lower[0] {
        return Err(IntersectionMaterializeError::UnsupportedBoundaryTopology);
    }
    let (start, end) = if sign * (range.1 - range.0) > 0.0 {
        (lower, upper)
    } else {
        (upper, lower)
    };
    let slope = (end[0] - start[0]) / (range.1 - range.0);
    Ok(ParametricCurve2D::Line {
        origin: [start[0] - slope * range.0, start[1]],
        direction: [slope, 0.0],
    })
}
