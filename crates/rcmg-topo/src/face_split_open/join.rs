//! 开放链连接不同边界分量；保持同一面，不伪造第二张面。
use super::*;
#[cfg(test)]
mod tests;

/// 连接不同边界环的结果；两端同环必须交给分面算子。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceBoundaryJoinResult {
    /// 未改变身份的材料面。
    pub face: FaceId,
    /// 保留的边界环；有外环时必须保留外环。
    pub retained_loop: LoopId,
    /// 从本面解绑的旧环；表项暂留，统一压实时回收。
    pub detached_loop: LoopId,
}

/// 开放边界连接的明确失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaceBoundaryJoinError {
    /// 原拓扑、链或端点不满足合同。
    Topology(OpenFaceSplitError),
    /// 输出出现次数超过调用方预算或算术溢出。
    Capacity,
}
impl fmt::Display for FaceBoundaryJoinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Topology(error) => write!(f, "边界连接失败: {error}"),
            Self::Capacity => f.write_str("边界连接超过出现次数预算"),
        }
    }
}
impl From<OpenFaceSplitError> for FaceBoundaryJoinError {
    fn from(error: OpenFaceSplitError) -> Self {
        Self::Topology(error)
    }
}

/// 在已验证的原子候选上连接外/内环或两个孔环；全部预检后才写入。
/// 链内部不得再与边界相交，端点须已由原投影/切边Owner锚定。
/// 新链以正反两次出现连接分量，不生成材料面；同一事务后续交线再分面。
/// 该接口不替代求交、面域准入或最终闭合/流形验证。
pub fn join_brep_face_boundary_loops_in_place(
    topology: &mut BRepTopology,
    face_id: FaceId,
    start_loop: LoopId,
    end_loop: LoopId,
    separator: &[FaceSplitOccurrence],
    max_occurrences: usize,
) -> Result<FaceBoundaryJoinResult, FaceBoundaryJoinError> {
    let source = topology
        .faces
        .get(face_id.0)
        .ok_or(OpenFaceSplitError::MissingFace(face_id))?;
    let belongs = |id| id == source.outer_loop || source.inner_loops.contains(&id);
    if start_loop == end_loop || !belongs(start_loop) || !belongs(end_loop) {
        return Err(OpenFaceSplitError::InvalidCapturedLoop.into());
    }
    let first_size = topology
        .loops
        .get(start_loop.0)
        .ok_or(OpenFaceSplitError::MissingLoop(start_loop))?
        .edges
        .len();
    let second_size = topology
        .loops
        .get(end_loop.0)
        .ok_or(OpenFaceSplitError::MissingLoop(end_loop))?
        .edges
        .len();
    let size = separator
        .len()
        .checked_mul(2)
        .and_then(|n| n.checked_add(first_size))
        .and_then(|n| n.checked_add(second_size))
        .ok_or(FaceBoundaryJoinError::Capacity)?;
    if size > max_occurrences {
        return Err(FaceBoundaryJoinError::Capacity);
    }
    let (start, end) = validate_separator(topology, separator, false)?;
    let a = ring_from(topology, face_id, start_loop, start)?;
    let b = ring_from(topology, face_id, end_loop, end)?;
    let retained = if end_loop == source.outer_loop {
        end_loop
    } else {
        start_loop
    };
    let detached = if retained == start_loop {
        end_loop
    } else {
        start_loop
    };
    let occurrences = separator_occurrences(separator, false)
        .chain(b)
        .chain(separator_occurrences(separator, true))
        .chain(a)
        .collect::<Vec<_>>();
    // 先准备所有出现位置，再替换本面两个环的原pcurve；其它面的同几何边不改写。
    topology.loops[retained.0].edges = occurrences.iter().map(|item| item.edge).collect();
    topology.faces[face_id.0]
        .inner_loops
        .retain(|id| *id != detached);
    topology
        .pcurves
        .retain(|p| p.face_id != face_id || (p.loop_id != start_loop && p.loop_id != end_loop));
    add_pcurves(topology, face_id, retained, occurrences);
    Ok(FaceBoundaryJoinResult {
        face: face_id,
        retained_loop: retained,
        detached_loop: detached,
    })
}

fn ring_from(
    topology: &BRepTopology,
    face: FaceId,
    ring: LoopId,
    vertex: VertexId,
) -> Result<Vec<LoopOccurrence>, OpenFaceSplitError> {
    let edges = &topology
        .loops
        .get(ring.0)
        .ok_or(OpenFaceSplitError::MissingLoop(ring))?
        .edges;
    let mut position = None;
    for (i, e) in edges.iter().enumerate() {
        if endpoints(topology, *e)?.0 == vertex && position.replace(i).is_some() {
            return Err(OpenFaceSplitError::InvalidBoundaryEndpoints);
        }
    }
    let position = position.ok_or(OpenFaceSplitError::InvalidBoundaryEndpoints)?;
    // 本事件一次扫描建立稠密出现索引，避免逐边全表查找退化为O(E*P)。
    let mut pcurves = alloc::vec![None;edges.len()];
    for p in topology
        .pcurves
        .iter()
        .filter(|p| p.face_id == face && p.loop_id == ring)
    {
        let slot = pcurves
            .get_mut(p.edge_index)
            .ok_or(OpenFaceSplitError::InvalidPCurve)?;
        if slot.replace(p).is_some() {
            return Err(OpenFaceSplitError::InvalidPCurve);
        }
    }
    let mut result = Vec::with_capacity(edges.len());
    for offset in 0..edges.len() {
        let i = (position + offset) % edges.len();
        let p = pcurves[i].ok_or(OpenFaceSplitError::MissingPCurve {
            face,
            loop_id: ring,
            edge_index: i,
        })?;
        if p.edge_id != edges[i].edge_id {
            return Err(OpenFaceSplitError::InvalidPCurve);
        }
        result.push(LoopOccurrence {
            edge: edges[i],
            pcurve: p.curve.clone(),
            parameter_range: p.parameter_range,
        });
    }
    Ok(result)
}
