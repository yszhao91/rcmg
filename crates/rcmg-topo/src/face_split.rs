//! B-Rep 面沿完全位于内部的闭合交线环事务化分裂。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use crate::{
    BRepPCurve, BRepTopology, EdgeId, EdgeOrientation, ExactParameterFaceDomain, FaceId, LoopId,
    OrientedEdge, PCurveDomainOptions, ParametricCurve2D,
};

#[cfg(test)]
mod tests;

/// 分裂闭环中的一次有向边出现及其面参数曲线。
#[derive(Debug, Clone, PartialEq)]
pub struct FaceSplitOccurrence {
    /// 有向三维边。
    pub edge: OrientedEdge,
    /// 该边在被分裂面参数域中的规范方向曲线。
    pub pcurve: ParametricCurve2D,
    /// 与三维边一致的原生参数范围。
    pub parameter_range: (f32, f32),
}

/// 面分裂后的稳定拓扑映射。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceSplitResult {
    /// 保留原 ID 的外侧面。
    pub outside_face: FaceId,
    /// 新创建的闭环内侧面。
    pub inside_face: FaceId,
    /// 外侧面新增的孔环。
    pub outside_hole_loop: LoopId,
    /// 内侧面的外环。
    pub inside_outer_loop: LoopId,
}

/// 闭合内环面分裂错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceSplitError {
    /// 面、环或边引用失效。
    InvalidTopology,
    /// 分裂闭环为空、断开或包含重复边。
    InvalidClosedLoop,
    /// p-curve 参数范围与三维边不一致。
    InvalidPCurve,
    /// 声明转移的孔环不属于原面。
    InvalidCapturedLoop,
}

impl fmt::Display for FaceSplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTopology => "闭环面分裂拓扑引用失效",
            Self::InvalidClosedLoop => "面分裂交线不是有效闭环",
            Self::InvalidPCurve => "面分裂 p-curve 与三维边参数不一致",
            Self::InvalidCapturedLoop => "待转移孔环不属于原面",
        };
        formatter.write_str(message)
    }
}

/// 沿完全位于面内部的闭合交线，把一张面事务化拆成内外两张面。
///
/// `captured_inner_loops` 必须列出位于闭环内部的原有孔环；其余孔环留在外侧面。
pub fn split_brep_face_by_closed_loop(
    topology: &mut BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
    captured_inner_loops: &[LoopId],
) -> Result<FaceSplitResult, FaceSplitError> {
    let mut candidate = topology.clone();
    let result = split_in_place(&mut candidate, face_id, separator, captured_inner_loops)?;
    candidate
        .validate()
        .map_err(|_| FaceSplitError::InvalidTopology)?;
    *topology = candidate;
    Ok(result)
}

fn split_in_place(
    topology: &mut BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
    captured_inner_loops: &[LoopId],
) -> Result<FaceSplitResult, FaceSplitError> {
    let source_face = topology
        .faces
        .get(face_id.0)
        .cloned()
        .ok_or(FaceSplitError::InvalidTopology)?;
    if separator.is_empty() || !closed_chain(topology, separator)? {
        return Err(FaceSplitError::InvalidClosedLoop);
    }
    let mut edge_ids = Vec::<EdgeId>::new();
    for occurrence in separator {
        if edge_ids.contains(&occurrence.edge.edge_id) {
            return Err(FaceSplitError::InvalidClosedLoop);
        }
        edge_ids.push(occurrence.edge.edge_id);
        let edge = topology
            .edges
            .get(occurrence.edge.edge_id.0)
            .ok_or(FaceSplitError::InvalidTopology)?;
        if edge.parameter_range != occurrence.parameter_range
            || occurrence.pcurve.validate().is_err()
        {
            return Err(FaceSplitError::InvalidPCurve);
        }
    }
    if captured_inner_loops
        .iter()
        .any(|loop_id| !source_face.inner_loops.contains(loop_id))
    {
        return Err(FaceSplitError::InvalidCapturedLoop);
    }

    let separator = inherit_source_outer_winding(topology, face_id, separator);

    let inside_outer_loop = topology.add_loop(true);
    topology.loops[inside_outer_loop.0].edges =
        separator.iter().map(|occurrence| occurrence.edge).collect();
    let outside_hole_loop = topology.add_loop(false);
    topology.loops[outside_hole_loop.0].edges = separator
        .iter()
        .rev()
        .map(|occurrence| reverse(occurrence.edge))
        .collect();

    let inside_face = topology.add_face(source_face.surface.clone(), inside_outer_loop);
    topology.faces[inside_face.0].orientation = source_face.orientation;
    topology.faces[inside_face.0].inner_loops = captured_inner_loops.to_vec();
    topology.faces[face_id.0]
        .inner_loops
        .retain(|loop_id| !captured_inner_loops.contains(loop_id));
    topology.faces[face_id.0].add_inner_loop(outside_hole_loop);

    for (edge_index, occurrence) in separator.iter().enumerate() {
        topology.add_pcurve(BRepPCurve {
            face_id: inside_face,
            loop_id: inside_outer_loop,
            edge_index,
            edge_id: occurrence.edge.edge_id,
            curve: occurrence.pcurve.clone(),
            parameter_range: occurrence.parameter_range,
        });
    }
    for (edge_index, occurrence) in separator.iter().rev().enumerate() {
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id: outside_hole_loop,
            edge_index,
            edge_id: occurrence.edge.edge_id,
            curve: occurrence.pcurve.clone(),
            parameter_range: occurrence.parameter_range,
        });
    }
    for pcurve in &mut topology.pcurves {
        if pcurve.face_id == face_id && captured_inner_loops.contains(&pcurve.loop_id) {
            pcurve.face_id = inside_face;
        }
    }
    for shell in &mut topology.shells {
        if let Some(index) = shell.faces.iter().position(|item| *item == face_id) {
            shell.faces.insert(index + 1, inside_face);
        }
    }
    Ok(FaceSplitResult {
        outside_face: face_id,
        inside_face,
        outside_hole_loop,
        inside_outer_loop,
    })
}

/// 继承源面的真实参数域绕向，避免把所有新外环错误地假定为逆时针。
fn inherit_source_outer_winding(
    topology: &BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
) -> Vec<FaceSplitOccurrence> {
    let options = PCurveDomainOptions {
        tolerance: 1.0e-5,
        max_depth: 12,
    };
    let source_is_clockwise = ExactParameterFaceDomain::from_topology(topology, face_id)
        .and_then(|domain| domain.outer.signed_area(options))
        .is_ok_and(|area| area < -options.tolerance * options.tolerance);
    if !source_is_clockwise {
        return separator.to_vec();
    }
    separator
        .iter()
        .rev()
        .map(|occurrence| FaceSplitOccurrence {
            edge: reverse(occurrence.edge),
            pcurve: occurrence.pcurve.clone(),
            parameter_range: occurrence.parameter_range,
        })
        .collect()
}

fn closed_chain(
    topology: &BRepTopology,
    separator: &[FaceSplitOccurrence],
) -> Result<bool, FaceSplitError> {
    for index in 0..separator.len() {
        let current = endpoints(topology, separator[index].edge)?;
        let next = endpoints(topology, separator[(index + 1) % separator.len()].edge)?;
        if current.1 != next.0 {
            return Ok(false);
        }
    }
    Ok(true)
}

fn endpoints(
    topology: &BRepTopology,
    occurrence: OrientedEdge,
) -> Result<(crate::VertexId, crate::VertexId), FaceSplitError> {
    let edge = topology
        .edges
        .get(occurrence.edge_id.0)
        .ok_or(FaceSplitError::InvalidTopology)?;
    Ok(match occurrence.orientation {
        EdgeOrientation::Forward => (edge.start_vertex, edge.end_vertex),
        EdgeOrientation::Reversed => (edge.end_vertex, edge.start_vertex),
    })
}

fn reverse(occurrence: OrientedEdge) -> OrientedEdge {
    match occurrence.orientation {
        EdgeOrientation::Forward => OrientedEdge::reversed(occurrence.edge_id),
        EdgeOrientation::Reversed => OrientedEdge::forward(occurrence.edge_id),
    }
}
