//! 同版精确拓扑的边使用索引；供只读边分类共享，单次O(face+coedge+edge)构建。
use super::{BRepTopology, EdgeOrientation, FaceId, LoopId};
use alloc::{vec, vec::Vec};

#[derive(Clone, Copy)]
pub(super) struct Occurrence {
    pub face: FaceId,
    pub loop_id: LoopId,
    pub index: usize,
    pub orientation: EdgeOrientation,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Uses {
    pub first: Option<Occurrence>,
    pub second: Option<Occurrence>,
    pub extra: bool,
}

/// 不替代完整拓扑验证；引用失效时不给分类证书，消费者保留所有边。
pub(super) fn edge_uses(topology: &BRepTopology) -> Option<Vec<Uses>> {
    let mut uses = vec![Uses::default(); topology.edges.len()];
    for face in &topology.faces {
        for id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
            let loop_item = topology.loops.get(id.0)?;
            for (index, edge) in loop_item.edges.iter().enumerate() {
                let pair = uses.get_mut(edge.edge_id.0)?;
                let occurrence = Occurrence {
                    face: face.id,
                    loop_id: *id,
                    index,
                    orientation: edge.orientation,
                };
                if pair.first.is_none() {
                    pair.first = Some(occurrence);
                } else if pair.second.is_none() {
                    pair.second = Some(occurrence);
                } else {
                    pair.extra = true;
                }
            }
        }
    }
    Some(uses)
}
