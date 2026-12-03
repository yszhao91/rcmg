//! 通过一对完整重合连接面焊接两个精确 B-Rep 实体。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeId, EdgeOrientation, FaceId};

use crate::{
    BooleanFragmentDecision, ClassifiedBooleanFragment, FragmentRebuildError, append_brep,
    rebuild_boolean_fragment_shells,
};

/// 完整连接面焊接结果。
#[derive(Debug, Clone)]
pub struct ExactFaceJoinResult {
    /// 删除内部连接面后的单一闭合实体拓扑。
    pub topology: BRepTopology,
    /// 目标体来源面到结果面的映射。
    pub target_faces: Vec<(FaceId, FaceId)>,
    /// 工具体来源面到结果面的映射。
    pub tool_faces: Vec<(FaceId, FaceId)>,
}

/// 完整连接面焊接错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactFaceJoinError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 输入拓扑无效。
    InvalidTopology,
    /// 指定面无效。
    InvalidFace,
    /// 当前操作不支持带内环的面。
    InnerLoopsUnsupported,
    /// 边界几何无法在容差内匹配。
    BoundaryMismatch,
    /// 无法唯一确定公共边界。
    NonUniqueBoundary,
    /// 拓扑片段重建失败。
    Rebuild(FragmentRebuildError),
    /// 结果包含不支持的多个壳。
    MultipleShells,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl fmt::Display for ExactFaceJoinError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("连接面焊接容差无效"),
            Self::InvalidTopology => formatter.write_str("连接面焊接输入拓扑无效"),
            Self::InvalidFace => formatter.write_str("连接面引用无效"),
            Self::InnerLoopsUnsupported => formatter.write_str("完整连接面当前不允许包含孔环"),
            Self::BoundaryMismatch => formatter.write_str("两张连接面的几何边界不完全重合"),
            Self::NonUniqueBoundary => formatter.write_str("连接面边界存在重复或非唯一匹配"),
            Self::Rebuild(error) => write!(formatter, "连接面闭壳重建失败: {error}"),
            Self::MultipleShells => formatter.write_str("连接后没有形成唯一外壳"),
            Self::InvalidResult => formatter.write_str("连接面焊接结果拓扑无效"),
        }
    }
}

impl std::error::Error for ExactFaceJoinError {}

/// 删除两张完整重合内部面，并沿其边界焊接两个实体。
pub fn join_brep_on_coincident_faces(
    target: &BRepTopology,
    target_face: FaceId,
    tool: &BRepTopology,
    tool_face: FaceId,
    tolerance: f32,
) -> Result<ExactFaceJoinResult, ExactFaceJoinError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactFaceJoinError::InvalidTolerance);
    }
    if target.validate().is_err() || tool.validate().is_err() {
        return Err(ExactFaceJoinError::InvalidTopology);
    }
    let target_boundary = face_boundary(target, target_face)?;
    let tool_boundary = face_boundary(tool, tool_face)?;
    if target_boundary.len() != tool_boundary.len() || target_boundary.len() < 3 {
        return Err(ExactFaceJoinError::BoundaryMismatch);
    }
    let matches = match_boundaries(target, &target_boundary, tool, &tool_boundary, tolerance)?;

    let mut combined = BRepTopology::new();
    let target_append = append_brep(&mut combined, target);
    let tool_append = append_brep(&mut combined, tool);
    for edge_match in &matches {
        let target_edge = target_append.edges[edge_match.target.0];
        let tool_edge = tool_append.edges[edge_match.tool.0];
        replace_edge_occurrences(
            &mut combined,
            tool_edge,
            target_edge,
            edge_match.reversed,
            &tool_append.loops,
        );
    }
    if combined.validate().is_err() {
        return Err(ExactFaceJoinError::InvalidTopology);
    }

    let discarded_target = target_append.faces[target_face.0];
    let discarded_tool = tool_append.faces[tool_face.0];
    let selections = target_append
        .faces
        .iter()
        .chain(tool_append.faces.iter())
        .copied()
        .map(|face_id| ClassifiedBooleanFragment {
            face_id,
            decision: if face_id == discarded_target || face_id == discarded_tool {
                BooleanFragmentDecision::Discard
            } else {
                BooleanFragmentDecision::Keep
            },
        })
        .collect::<Vec<_>>();
    let mut rebuilt = rebuild_boolean_fragment_shells(&combined, &selections, tolerance)
        .map_err(ExactFaceJoinError::Rebuild)?;
    if rebuilt.shell_ids.len() != 1 {
        return Err(ExactFaceJoinError::MultipleShells);
    }
    rebuilt.topology.solids.clear();
    rebuilt.topology.add_solid(rebuilt.shell_ids[0]);
    if rebuilt.topology.validate().is_err() {
        return Err(ExactFaceJoinError::InvalidResult);
    }
    let mut target_faces = Vec::new();
    let mut tool_faces = Vec::new();
    for (combined_face, result_face) in rebuilt.face_map {
        if let Some(index) = target_append
            .faces
            .iter()
            .position(|value| *value == combined_face)
        {
            target_faces.push((FaceId(index), result_face));
        } else if let Some(index) = tool_append
            .faces
            .iter()
            .position(|value| *value == combined_face)
        {
            tool_faces.push((FaceId(index), result_face));
        }
    }
    Ok(ExactFaceJoinResult {
        topology: rebuilt.topology,
        target_faces,
        tool_faces,
    })
}

#[derive(Debug, Clone, Copy)]
struct BoundaryMatch {
    target: EdgeId,
    tool: EdgeId,
    reversed: bool,
}

fn face_boundary(
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<Vec<EdgeId>, ExactFaceJoinError> {
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(ExactFaceJoinError::InvalidFace)?;
    if !face.inner_loops.is_empty() {
        return Err(ExactFaceJoinError::InnerLoopsUnsupported);
    }
    let loop_item = topology
        .loops
        .get(face.outer_loop.0)
        .ok_or(ExactFaceJoinError::InvalidFace)?;
    Ok(loop_item.edges.iter().map(|item| item.edge_id).collect())
}

fn match_boundaries(
    target: &BRepTopology,
    target_edges: &[EdgeId],
    tool: &BRepTopology,
    tool_edges: &[EdgeId],
    tolerance: f32,
) -> Result<Vec<BoundaryMatch>, ExactFaceJoinError> {
    let mut result = Vec::with_capacity(tool_edges.len());
    for tool_id in tool_edges {
        let (tool_start, tool_end) = endpoints(tool, *tool_id)?;
        let candidates = target_edges
            .iter()
            .filter_map(|target_id| {
                let (target_start, target_end) = endpoints(target, *target_id).ok()?;
                if near(tool_start, target_start, tolerance)
                    && near(tool_end, target_end, tolerance)
                {
                    Some(BoundaryMatch {
                        target: *target_id,
                        tool: *tool_id,
                        reversed: false,
                    })
                } else if near(tool_start, target_end, tolerance)
                    && near(tool_end, target_start, tolerance)
                {
                    Some(BoundaryMatch {
                        target: *target_id,
                        tool: *tool_id,
                        reversed: true,
                    })
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        if candidates.len() != 1 {
            return Err(if candidates.is_empty() {
                ExactFaceJoinError::BoundaryMismatch
            } else {
                ExactFaceJoinError::NonUniqueBoundary
            });
        }
        if result
            .iter()
            .any(|item: &BoundaryMatch| item.target == candidates[0].target)
        {
            return Err(ExactFaceJoinError::NonUniqueBoundary);
        }
        result.push(candidates[0]);
    }
    Ok(result)
}

fn replace_edge_occurrences(
    topology: &mut BRepTopology,
    source: EdgeId,
    target: EdgeId,
    reversed: bool,
    tool_loops: &[rcmg_topo::LoopId],
) {
    for loop_id in tool_loops {
        for occurrence in &mut topology.loops[loop_id.0].edges {
            if occurrence.edge_id == source {
                occurrence.edge_id = target;
                if reversed {
                    occurrence.orientation = reverse(occurrence.orientation);
                }
            }
        }
    }
    for pcurve in &mut topology.pcurves {
        if tool_loops.contains(&pcurve.loop_id) && pcurve.edge_id == source {
            pcurve.edge_id = target;
        }
    }
}

fn endpoints(
    topology: &BRepTopology,
    edge_id: EdgeId,
) -> Result<(XYZ<f32>, XYZ<f32>), ExactFaceJoinError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactFaceJoinError::InvalidFace)?;
    let start = topology
        .vertices
        .get(edge.start_vertex.0)
        .ok_or(ExactFaceJoinError::InvalidFace)?
        .point;
    let end = topology
        .vertices
        .get(edge.end_vertex.0)
        .ok_or(ExactFaceJoinError::InvalidFace)?
        .point;
    Ok((start, end))
}

fn reverse(value: EdgeOrientation) -> EdgeOrientation {
    match value {
        EdgeOrientation::Forward => EdgeOrientation::Reversed,
        EdgeOrientation::Reversed => EdgeOrientation::Forward,
    }
}

fn near(left: XYZ<f32>, right: XYZ<f32>, tolerance: f32) -> bool {
    (left - right).length() <= tolerance
}
