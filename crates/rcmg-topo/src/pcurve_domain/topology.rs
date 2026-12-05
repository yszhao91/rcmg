//! 原BRep到材料参数域的只读投影；原Loop/Edge/PCurve身份仍由拓扑保存。
use super::*;
use crate::{BRepTopology, EdgeOrientation, FaceId};

impl ExactParameterFaceDomain {
    /// 从 B-Rep 面的全部 p-curve 关联构造参数面域。
    pub fn from_topology(
        topology: &BRepTopology,
        face_id: FaceId,
    ) -> Result<Self, PCurveDomainError> {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(PCurveDomainError::InvalidTopology)?;
        let outer = collect_loop(topology, face_id, face.outer_loop)?;
        let mut holes = Vec::new();
        for item in project_face_inner_boundaries(topology, face_id)? {
            if let ParameterInnerBoundary::Material { boundary, .. } = item {
                holes.push(boundary);
            }
        }
        Ok(Self { outer, holes })
    }
}

pub(super) fn collect_loop(
    topology: &BRepTopology,
    face_id: FaceId,
    loop_id: crate::LoopId,
) -> Result<ExactParameterLoop, PCurveDomainError> {
    let loop_item = topology
        .loops
        .get(loop_id.0)
        .ok_or(PCurveDomainError::InvalidTopology)?;
    let segments = loop_item
        .edges
        .iter()
        .enumerate()
        .map(|(edge_index, occurrence)| {
            let pcurve = topology
                .pcurve(face_id, loop_id, edge_index)
                .ok_or(PCurveDomainError::MissingPCurve)?;
            Ok(OrientedPCurveSegment {
                curve: pcurve.curve.clone(),
                parameter_range: pcurve.parameter_range,
                reversed: occurrence.orientation == EdgeOrientation::Reversed,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if segments.is_empty() {
        return Err(PCurveDomainError::InvalidTopology);
    }
    Ok(ExactParameterLoop { segments })
}
