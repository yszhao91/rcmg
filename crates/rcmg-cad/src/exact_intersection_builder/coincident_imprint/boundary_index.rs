//! 重合压印所需的面边界与同支撑内部接缝索引。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, EdgeId, FaceId};

use crate::exact_face_support_intersection::supports_are_coincident;

use super::CoincidentFaceImprintError;

/// 单张修剪面在一次布尔构建期间可复用的边界索引。
pub(crate) struct PreparedFaceBoundary {
    edges: Vec<EdgeId>,
    internal_same_support_seams: Vec<EdgeId>,
}

impl PreparedFaceBoundary {
    /// 一次提取边界，并缓存与相邻同支撑面共享的内部接缝。
    pub(crate) fn new(
        topology: &BRepTopology,
        face_id: FaceId,
        topology_index: &TopologyBoundaryIndex,
        tolerance: f32,
    ) -> Result<Self, CoincidentFaceImprintError> {
        let edges = face_edges(topology, face_id)?;
        let source = topology
            .faces
            .get(face_id.0)
            .ok_or(CoincidentFaceImprintError::InvalidTopology)?;
        let mut internal_same_support_seams = Vec::new();
        for edge in &edges {
            let adjacent_faces = topology_index
                .edge_faces
                .get(edge.0)
                .ok_or(CoincidentFaceImprintError::InvalidTopology)?;
            for adjacent_id in adjacent_faces.iter().copied() {
                if adjacent_id == face_id {
                    continue;
                }
                let adjacent = topology
                    .faces
                    .get(adjacent_id.0)
                    .ok_or(CoincidentFaceImprintError::InvalidTopology)?;
                if supports_are_coincident(&source.surface, &adjacent.surface, tolerance) {
                    internal_same_support_seams.push(*edge);
                    break;
                }
            }
        }
        Ok(Self {
            edges,
            internal_same_support_seams,
        })
    }

    pub(crate) fn edges(&self) -> &[EdgeId] {
        &self.edges
    }

    pub(crate) fn is_internal_same_support_seam(&self, edge: EdgeId) -> bool {
        self.internal_same_support_seams.contains(&edge)
    }
}

/// 单个操作数在一次交集构建期间共享的边到邻接面索引。
pub(crate) struct TopologyBoundaryIndex {
    edge_faces: Vec<Vec<FaceId>>,
}

impl TopologyBoundaryIndex {
    pub(crate) fn new(topology: &BRepTopology) -> Result<Self, CoincidentFaceImprintError> {
        let mut edge_faces = alloc::vec![Vec::new(); topology.edges.len()];
        for face_index in 0..topology.faces.len() {
            let face_id = FaceId(face_index);
            for edge_id in face_edges(topology, face_id)? {
                let adjacent = edge_faces
                    .get_mut(edge_id.0)
                    .ok_or(CoincidentFaceImprintError::InvalidTopology)?;
                adjacent.push(face_id);
            }
        }
        Ok(Self { edge_faces })
    }
}

fn face_edges(
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<Vec<EdgeId>, CoincidentFaceImprintError> {
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(CoincidentFaceImprintError::InvalidTopology)?;
    let mut result = Vec::new();
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        let loop_item = topology
            .loops
            .get(loop_id.0)
            .ok_or(CoincidentFaceImprintError::InvalidTopology)?;
        for usage in &loop_item.edges {
            if !result.contains(&usage.edge_id) {
                result.push(usage.edge_id);
            }
        }
    }
    Ok(result)
}
