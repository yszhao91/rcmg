//! 已获证同域Face的指定分隔边拼接；同一原trace保留未指定参数接缝的两个occurrence。
use super::OuterBoundaryJoinError as Error;
use crate::edge_erase::walk::{Darts, Workspace};
use crate::{BRepEdgeEraseError, BRepTopology, EdgeId, FaceId, LoopId, OrientedEdge};
use alloc::{collections::BTreeSet, vec::Vec};

/// 一个输出有向边及其真正原Face/Loop/位置；周期缝同Edge的两pcurve不能只按EdgeId选行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BRepBoundaryOccurrence {
    /// 来源Face。
    pub face: FaceId,
    /// 来源Loop。
    pub loop_id: LoopId,
    /// 来源Loop的原位置（不受结果方向影响）。
    pub edge_index: usize,
    /// 输出统一有效面方向的有向边；调用方若选反向Face框需同时反向整个输出环。
    pub edge: OrientedEdge,
}

/// 仅移除指定双use分隔边，沿原next/twin拼接已获证同域面片。
///
/// 调用者另证同壳/同支撑/真实参数域及材质资格。返回原occurrence，不重写几何/pcurve，
/// 不抵消其它双use（周期缝不是平面悬枝），不按坐标焊接。预算为实际读取/存储逻辑条目，非字节保证。
pub fn splice_brep_selected_face_boundaries(
    topology: &BRepTopology,
    faces: &[FaceId],
    separators: &BTreeSet<EdgeId>,
    max_entries: usize,
) -> Result<Vec<Vec<BRepBoundaryOccurrence>>, Error> {
    if faces.len() < 2 || separators.is_empty() {
        return Err(Error::UnsupportedSeparator);
    }
    if faces.len() > max_entries || separators.len() > max_entries {
        return Err(Error::Budget);
    }
    let members = faces.iter().map(|f| f.0).collect::<BTreeSet<_>>();
    if members.len() != faces.len() || members.iter().any(|&f| f >= topology.faces.len()) {
        return Err(Error::InvalidTopology);
    }
    let mut count = topology
        .edges
        .len()
        .checked_add(topology.faces.len())
        .and_then(|v| v.checked_add(topology.vertices.len()))
        .ok_or(Error::Budget)?;
    for face in &topology.faces {
        for id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
            let ring = topology.loops.get(id.0).ok_or(Error::InvalidTopology)?;
            count = count
                .checked_add(ring.edges.len().checked_mul(10).ok_or(Error::Budget)?)
                .ok_or(Error::Budget)?;
            if count > max_entries {
                return Err(Error::Budget);
            }
        }
    }
    if count > max_entries {
        return Err(Error::Budget);
    }
    let darts = Darts::build(topology).map_err(map)?;
    for edge in separators {
        let uses = darts.by_edge.get(edge.0).ok_or(Error::InvalidTopology)?;
        let [a, b] = uses.as_slice() else {
            return Err(Error::UnsupportedSeparator);
        };
        if !members.contains(&darts.items[*a].face)
            || !members.contains(&darts.items[*b].face)
            || darts.items[*a].face == darts.items[*b].face
            || darts.items[*a].edge.orientation == darts.items[*b].edge.orientation
        {
            return Err(Error::UnsupportedSeparator);
        }
    }
    let mut work = Workspace::new(darts.items.len());
    let active = darts
        .cancel_selected(faces, separators, &mut work)
        .map_err(map)?;
    darts.trace(&active, &mut work).map_err(map).map(|walks| {
        walks
            .into_iter()
            .map(|walk| {
                walk.into_iter()
                    .map(|at| {
                        let row = &darts.items[at];
                        BRepBoundaryOccurrence {
                            face: FaceId(row.face),
                            loop_id: row.loop_id,
                            edge_index: row.edge_index,
                            edge: row.edge,
                        }
                    })
                    .collect()
            })
            .collect()
    })
}
fn map(error: BRepEdgeEraseError) -> Error {
    match error {
        BRepEdgeEraseError::Budget => Error::Budget,
        BRepEdgeEraseError::InvalidTopology => Error::InvalidTopology,
        _ => Error::UnsupportedSeparator,
    }
}
#[cfg(test)]
mod tests;
