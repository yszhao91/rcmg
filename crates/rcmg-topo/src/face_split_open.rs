//! B-Rep 面沿连接外环两个已有顶点的开放交线链事务化分裂。

extern crate alloc;
mod join;
pub use join::{
    FaceBoundaryJoinError, FaceBoundaryJoinResult, join_brep_face_boundary_loops_in_place,
};

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use crate::{
    BRepPCurve, BRepTopology, EdgeId, EdgeOrientation, FaceId, FaceSplitOccurrence, LoopId,
    OrientedEdge, ParametricCurve2D, VertexId,
};

/// 开放链面分裂后的稳定拓扑映射。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenFaceSplitResult {
    /// 保留原 ID 的第一张面。
    pub first_face: FaceId,
    /// 新创建的第二张面。
    pub second_face: FaceId,
    /// 复用原 ID 的第一外环。
    pub first_outer_loop: LoopId,
    /// 新创建的第二外环。
    pub second_outer_loop: LoopId,
}

/// 开放链面分裂错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenFaceSplitError {
    /// 面、环、边、顶点或 p-curve 引用失效。
    InvalidTopology,
    /// 目标面引用不存在。
    MissingFace(FaceId),
    /// 目标环引用不存在。
    MissingLoop(LoopId),
    /// 分隔链或边界环引用了不存在的边。
    MissingEdge(EdgeId),
    /// 指定面环出现位置缺少 p-curve。
    MissingPCurve {
        /// p-curve 所属面。
        face: FaceId,
        /// p-curve 所属环。
        loop_id: LoopId,
        /// 边在环中的出现位置。
        edge_index: usize,
    },
    /// 分裂事务生成了引用或 p-curve 契约无效的候选拓扑。
    InvalidResult(String),
    /// 分裂链为空、闭合、断开或包含重复边。
    InvalidOpenChain,
    /// 分裂链端点不是原外环中的唯一顶点。
    InvalidBoundaryEndpoints,
    /// p-curve 参数范围与三维边不一致。
    InvalidPCurve,
    /// 声明转移到第二张面的孔环不属于原面。
    InvalidCapturedLoop,
}

impl fmt::Display for OpenFaceSplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTopology => formatter.write_str("开放链面分裂拓扑引用失效"),
            Self::MissingFace(face) => write!(formatter, "开放链面分裂缺少面 {face:?}"),
            Self::MissingLoop(loop_id) => write!(formatter, "开放链面分裂缺少环 {loop_id:?}"),
            Self::MissingEdge(edge) => write!(formatter, "开放链面分裂缺少边 {edge:?}"),
            Self::MissingPCurve {
                face,
                loop_id,
                edge_index,
            } => write!(
                formatter,
                "开放链面分裂缺少 p-curve: face={face:?}, loop={loop_id:?}, occurrence={edge_index}"
            ),
            Self::InvalidResult(error) => {
                write!(formatter, "开放链面分裂候选拓扑无效: {error}")
            }
            Self::InvalidOpenChain => formatter.write_str("面分裂交线不是有效开放链"),
            Self::InvalidBoundaryEndpoints => formatter.write_str("开放链端点不是外环唯一顶点"),
            Self::InvalidPCurve => formatter.write_str("开放链 p-curve 与三维边参数不一致"),
            Self::InvalidCapturedLoop => formatter.write_str("待转移孔环不属于原面"),
        }
    }
}

#[derive(Clone)]
struct LoopOccurrence {
    edge: OrientedEdge,
    pcurve: ParametricCurve2D,
    parameter_range: (f32, f32),
}

/// 沿连接原外环两个已有顶点的交线链，把一张面事务式拆成两张面。
pub fn split_brep_face_by_open_chain(
    topology: &mut BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
    second_inner_loops: &[LoopId],
) -> Result<OpenFaceSplitResult, OpenFaceSplitError> {
    let mut candidate = topology.clone();
    let result = split_in_place(
        &mut candidate,
        face_id,
        separator,
        second_inner_loops,
        false,
    )?;
    candidate
        .validate()
        .map_err(|error| OpenFaceSplitError::InvalidResult(error.to_string()))?;
    *topology = candidate;
    Ok(result)
}

/// 在调用方已持有可回滚事务副本时原地拆分开放链。
///
/// 本入口跳过整份拓扑克隆和全局校验；调用方必须在批量编辑提交前统一调用
/// [`BRepTopology::validate`]，错误时丢弃整个事务副本。
pub fn split_brep_face_by_open_chain_in_place(
    topology: &mut BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
    second_inner_loops: &[LoopId],
) -> Result<OpenFaceSplitResult, OpenFaceSplitError> {
    split_in_place(topology, face_id, separator, second_inner_loops, false)
}

/// 沿跨越周期缝两侧的闭合三维链分面；两个端点共享顶点但属于不同边界出现位置。
pub fn split_brep_face_by_periodic_chain(
    topology: &mut BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
    second_inner_loops: &[LoopId],
) -> Result<OpenFaceSplitResult, OpenFaceSplitError> {
    let mut candidate = topology.clone();
    let result = split_in_place(&mut candidate, face_id, separator, second_inner_loops, true)?;
    candidate
        .validate()
        .map_err(|error| OpenFaceSplitError::InvalidResult(error.to_string()))?;
    *topology = candidate;
    Ok(result)
}

/// 在调用方已持有可回滚事务副本时原地拆分周期链。
pub fn split_brep_face_by_periodic_chain_in_place(
    topology: &mut BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
    second_inner_loops: &[LoopId],
) -> Result<OpenFaceSplitResult, OpenFaceSplitError> {
    split_in_place(topology, face_id, separator, second_inner_loops, true)
}

fn split_in_place(
    topology: &mut BRepTopology,
    face_id: FaceId,
    separator: &[FaceSplitOccurrence],
    second_inner_loops: &[LoopId],
    periodic: bool,
) -> Result<OpenFaceSplitResult, OpenFaceSplitError> {
    let source_face = topology
        .faces
        .get(face_id.0)
        .cloned()
        .ok_or(OpenFaceSplitError::MissingFace(face_id))?;
    if second_inner_loops
        .iter()
        .any(|loop_id| !source_face.inner_loops.contains(loop_id))
    {
        return Err(OpenFaceSplitError::InvalidCapturedLoop);
    }
    let (start, end) = validate_separator(topology, separator, periodic)?;
    let (first_boundary, second_boundary) = if periodic {
        periodic_paths(topology, face_id, source_face.outer_loop, start, separator)?
    } else {
        (
            boundary_path(topology, face_id, source_face.outer_loop, end, start)?,
            boundary_path(topology, face_id, source_face.outer_loop, start, end)?,
        )
    };
    if first_boundary.len() + second_boundary.len()
        != topology.loops[source_face.outer_loop.0].edges.len()
    {
        return Err(OpenFaceSplitError::InvalidBoundaryEndpoints);
    }
    let first_outer_loop = source_face.outer_loop;
    let second_outer_loop = topology.add_loop(true);
    let first_occurrences = separator_occurrences(separator, false)
        .chain(first_boundary)
        .collect::<Vec<_>>();
    let second_occurrences = separator_occurrences(separator, true)
        .chain(second_boundary)
        .collect::<Vec<_>>();
    topology.loops[first_outer_loop.0].edges =
        first_occurrences.iter().map(|item| item.edge).collect();
    topology.loops[second_outer_loop.0].edges =
        second_occurrences.iter().map(|item| item.edge).collect();
    topology
        .pcurves
        .retain(|pcurve| !(pcurve.face_id == face_id && pcurve.loop_id == first_outer_loop));
    let second_face = topology.add_face(source_face.surface.clone(), second_outer_loop);
    topology.faces[second_face.0].orientation = source_face.orientation;
    topology.faces[second_face.0].inner_loops = second_inner_loops.to_vec();
    topology.faces[face_id.0]
        .inner_loops
        .retain(|loop_id| !second_inner_loops.contains(loop_id));
    add_pcurves(topology, face_id, first_outer_loop, first_occurrences);
    add_pcurves(topology, second_face, second_outer_loop, second_occurrences);
    for pcurve in &mut topology.pcurves {
        if pcurve.face_id == face_id && second_inner_loops.contains(&pcurve.loop_id) {
            pcurve.face_id = second_face;
        }
    }
    for shell in &mut topology.shells {
        if let Some(index) = shell.faces.iter().position(|item| *item == face_id) {
            shell.faces.insert(index + 1, second_face);
        }
    }
    Ok(OpenFaceSplitResult {
        first_face: face_id,
        second_face,
        first_outer_loop,
        second_outer_loop,
    })
}

fn validate_separator(
    topology: &BRepTopology,
    separator: &[FaceSplitOccurrence],
    periodic: bool,
) -> Result<(VertexId, VertexId), OpenFaceSplitError> {
    if separator.is_empty() {
        return Err(OpenFaceSplitError::InvalidOpenChain);
    }
    let mut used = Vec::<EdgeId>::new();
    let mut chain_start = None;
    let mut previous_end = None;
    for occurrence in separator {
        if used.contains(&occurrence.edge.edge_id) {
            return Err(OpenFaceSplitError::InvalidOpenChain);
        }
        used.push(occurrence.edge.edge_id);
        let edge = topology
            .edges
            .get(occurrence.edge.edge_id.0)
            .ok_or(OpenFaceSplitError::MissingEdge(occurrence.edge.edge_id))?;
        if edge.parameter_range != occurrence.parameter_range
            || occurrence.pcurve.validate().is_err()
        {
            return Err(OpenFaceSplitError::InvalidPCurve);
        }
        let endpoints = endpoints(topology, occurrence.edge)?;
        if previous_end.is_some_and(|vertex| vertex != endpoints.0) {
            return Err(OpenFaceSplitError::InvalidOpenChain);
        }
        chain_start.get_or_insert(endpoints.0);
        previous_end = Some(endpoints.1);
    }
    let start = chain_start.ok_or(OpenFaceSplitError::InvalidOpenChain)?;
    let end = previous_end.ok_or(OpenFaceSplitError::InvalidOpenChain)?;
    if (start == end) != periodic {
        return Err(OpenFaceSplitError::InvalidOpenChain);
    }
    Ok((start, end))
}

fn periodic_paths(
    topology: &BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    vertex: VertexId,
    separator: &[FaceSplitOccurrence],
) -> Result<(Vec<LoopOccurrence>, Vec<LoopOccurrence>), OpenFaceSplitError> {
    let edges = &topology.loops[loop_id.0].edges;
    let starts = edges
        .iter()
        .enumerate()
        .filter_map(|(index, edge)| {
            endpoints(topology, *edge)
                .ok()
                .filter(|pair| pair.0 == vertex)
                .map(|_| index)
        })
        .collect::<Vec<_>>();
    if starts.len() != 2 {
        return Err(OpenFaceSplitError::InvalidBoundaryEndpoints);
    }
    let path = |start: usize, end: usize| -> Result<Vec<LoopOccurrence>, OpenFaceSplitError> {
        let mut result = Vec::new();
        let mut index = start;
        loop {
            let pcurve = topology.pcurve(face_id, loop_id, index).ok_or(
                OpenFaceSplitError::MissingPCurve {
                    face: face_id,
                    loop_id,
                    edge_index: index,
                },
            )?;
            result.push(LoopOccurrence {
                edge: edges[index],
                pcurve: pcurve.curve.clone(),
                parameter_range: pcurve.parameter_range,
            });
            index = (index + 1) % edges.len();
            if index == end {
                break;
            }
        }
        Ok(result)
    };
    let first = path(starts[0], starts[1])?;
    let second = path(starts[1], starts[0])?;
    let last = separator
        .last()
        .ok_or(OpenFaceSplitError::InvalidOpenChain)?;
    let end = last
        .pcurve
        .evaluate(if last.edge.orientation == EdgeOrientation::Forward {
            last.parameter_range.1
        } else {
            last.parameter_range.0
        })
        .map_err(|_| OpenFaceSplitError::InvalidPCurve)?;
    let distance = |items: &[LoopOccurrence]| -> Result<f32, OpenFaceSplitError> {
        let item = &items[0];
        let start = item
            .pcurve
            .evaluate(if item.edge.orientation == EdgeOrientation::Forward {
                item.parameter_range.0
            } else {
                item.parameter_range.1
            })
            .map_err(|_| OpenFaceSplitError::InvalidPCurve)?;
        Ok((start[0] - end[0]).powi(2) + (start[1] - end[1]).powi(2))
    };
    if distance(&first)? <= distance(&second)? {
        Ok((first, second))
    } else {
        Ok((second, first))
    }
}

fn boundary_path(
    topology: &BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    start: VertexId,
    end: VertexId,
) -> Result<Vec<LoopOccurrence>, OpenFaceSplitError> {
    let loop_item = topology
        .loops
        .get(loop_id.0)
        .ok_or(OpenFaceSplitError::MissingLoop(loop_id))?;
    let starts = loop_item
        .edges
        .iter()
        .enumerate()
        .filter_map(|(index, edge)| {
            endpoints(topology, *edge)
                .ok()
                .filter(|value| value.0 == start)
                .map(|_| index)
        })
        .collect::<Vec<_>>();
    if starts.len() != 1 {
        return Err(OpenFaceSplitError::InvalidBoundaryEndpoints);
    }
    let mut result = Vec::new();
    for offset in 0..loop_item.edges.len() {
        let index = (starts[0] + offset) % loop_item.edges.len();
        let edge = loop_item.edges[index];
        let pcurve =
            topology
                .pcurve(face_id, loop_id, index)
                .ok_or(OpenFaceSplitError::MissingPCurve {
                    face: face_id,
                    loop_id,
                    edge_index: index,
                })?;
        result.push(LoopOccurrence {
            edge,
            pcurve: pcurve.curve.clone(),
            parameter_range: pcurve.parameter_range,
        });
        if endpoints(topology, edge)?.1 == end {
            return Ok(result);
        }
    }
    Err(OpenFaceSplitError::InvalidBoundaryEndpoints)
}

fn separator_occurrences(
    separator: &[FaceSplitOccurrence],
    reversed: bool,
) -> impl Iterator<Item = LoopOccurrence> + '_ {
    let values = separator
        .iter()
        .map(|item| LoopOccurrence {
            edge: item.edge,
            pcurve: item.pcurve.clone(),
            parameter_range: item.parameter_range,
        })
        .collect::<Vec<_>>();
    let values = if reversed {
        values
            .into_iter()
            .rev()
            .map(|mut item| {
                item.edge = reverse(item.edge);
                item
            })
            .collect()
    } else {
        values
    };
    values.into_iter()
}

fn add_pcurves(
    topology: &mut BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    occurrences: Vec<LoopOccurrence>,
) {
    for (edge_index, occurrence) in occurrences.into_iter().enumerate() {
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index,
            edge_id: occurrence.edge.edge_id,
            curve: occurrence.pcurve,
            parameter_range: occurrence.parameter_range,
        });
    }
}

fn endpoints(
    topology: &BRepTopology,
    occurrence: OrientedEdge,
) -> Result<(VertexId, VertexId), OpenFaceSplitError> {
    let edge = topology
        .edges
        .get(occurrence.edge_id.0)
        .ok_or(OpenFaceSplitError::MissingEdge(occurrence.edge_id))?;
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
