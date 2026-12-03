//! 开放交线链与外边界共同形成的新面孔环归属规划。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{
    BRepTopology, EdgeOrientation, ExactParameterFaceDomain, ExactParameterLoop, FaceId, LoopId,
    OrientedPCurveSegment, PCurveDomainOptions, VertexId,
};

use crate::{
    ExactAnalyticSurface, ExactIntersectionGraph, ExactLoopAssignmentError, FaceIntersectionChain,
    IntersectionComponentKind, IntersectionMaterializeOptions,
    exact_loop_assignment::{classify_inner_loops, separator_segments},
    exact_intersection_trim::FaceParameterization,
};

/// 自动判断开放链分裂后应转移到第二张面的孔环。
pub fn plan_open_chain_second_inner_loops(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: ExactAnalyticSurface,
    start_vertex: VertexId,
    end_vertex: VertexId,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
    plan_open_chain_second_inner_loops_on_face(OpenChainLoopAssignmentRequest {
        topology,
        graph,
        chain,
        target_face: chain.face.face_id,
        surface,
        start_vertex,
        end_vertex,
        options,
    })
}

/// 开放链孔环归属的完整具名输入。
pub struct OpenChainLoopAssignmentRequest<'a> {
    /// 交线将被物化到的拓扑。
    pub topology: &'a BRepTopology,
    /// 精确面交图。
    pub graph: &'a ExactIntersectionGraph,
    /// 待分配的开放交线链。
    pub chain: &'a FaceIntersectionChain,
    /// 接收内环的目标面。
    pub target_face: FaceId,
    /// 目标面的解析曲面。
    pub surface: ExactAnalyticSurface,
    /// 开放链起点顶点。
    pub start_vertex: VertexId,
    /// 开放链终点顶点。
    pub end_vertex: VertexId,
    /// 交线物化选项。
    pub options: IntersectionMaterializeOptions,
}

/// 自动判断开放链分裂指定后代面后应转移到第二张面的孔环。
pub fn plan_open_chain_second_inner_loops_on_face(
    request: OpenChainLoopAssignmentRequest<'_>,
) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
    let OpenChainLoopAssignmentRequest {
        topology,
        graph,
        chain,
        target_face,
        surface,
        start_vertex,
        end_vertex,
        options,
    } = request;
    plan_open_chain_second_inner_loops_on_face_parameterized(
        ParameterizedOpenChainLoopAssignmentRequest {
            topology,
            graph,
            chain,
            target_face,
            surface: FaceParameterization::analytic(surface),
            start_vertex,
            end_vertex,
            options,
        },
    )
}

#[derive(Clone, Copy)]
pub(crate) struct ParameterizedOpenChainLoopAssignmentRequest<'a> {
    pub(crate) topology: &'a BRepTopology,
    pub(crate) graph: &'a ExactIntersectionGraph,
    pub(crate) chain: &'a FaceIntersectionChain,
    pub(crate) target_face: FaceId,
    pub(crate) surface: FaceParameterization<'a>,
    pub(crate) start_vertex: VertexId,
    pub(crate) end_vertex: VertexId,
    pub(crate) options: IntersectionMaterializeOptions,
}

pub(crate) fn plan_open_chain_second_inner_loops_on_face_parameterized(
    request: ParameterizedOpenChainLoopAssignmentRequest<'_>,
) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
    let ParameterizedOpenChainLoopAssignmentRequest {
        topology,
        graph,
        chain,
        target_face,
        surface,
        start_vertex,
        end_vertex,
        options,
    } = request;
    if chain.kind != IntersectionComponentKind::OpenChain
        || chain.ordered_edges.is_empty()
        || !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || options.max_depth == 0
    {
        return Err(ExactLoopAssignmentError::InvalidInput);
    }
    let face_id = target_face;
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(ExactLoopAssignmentError::InvalidInput)?;
    if face.inner_loops.is_empty() {
        return Ok(Vec::new());
    }
    let domain = ExactParameterFaceDomain::from_topology(topology, face_id)
        .map_err(ExactLoopAssignmentError::ParameterDomain)?;
    let mut segments = separator_segments(graph, chain, surface, options)?;
    segments.reverse();
    for segment in &mut segments {
        segment.reversed = !segment.reversed;
    }
    anchor_separator_endpoints(&request, &mut segments)?;
    segments.extend(boundary_path(
        topology,
        face_id,
        face.outer_loop,
        start_vertex,
        end_vertex,
    )?);
    classify_inner_loops(
        &face.inner_loops,
        &domain.holes,
        &ExactParameterLoop { segments },
        surface.u_period(),
        PCurveDomainOptions {
            tolerance: options.parameter_tolerance,
            max_depth: options.max_depth,
        },
    )
}

fn anchor_separator_endpoints(
    request: &ParameterizedOpenChainLoopAssignmentRequest<'_>,
    segments: &mut [OrientedPCurveSegment],
) -> Result<(), ExactLoopAssignmentError> {
    let ParameterizedOpenChainLoopAssignmentRequest {
        topology,
        graph,
        chain,
        surface,
        start_vertex,
        end_vertex,
        options,
        ..
    } = *request;
    let chain_start = chain
        .start_node
        .and_then(|id| graph.nodes.get(id.0))
        .ok_or(ExactLoopAssignmentError::InvalidInput)?
        .point;
    let chain_end = chain
        .end_node
        .and_then(|id| graph.nodes.get(id.0))
        .ok_or(ExactLoopAssignmentError::InvalidInput)?
        .point;
    let start = topology
        .vertices
        .get(start_vertex.0)
        .ok_or(ExactLoopAssignmentError::InvalidInput)?;
    let end = topology
        .vertices
        .get(end_vertex.0)
        .ok_or(ExactLoopAssignmentError::InvalidInput)?;
    if (chain_start - start.point).length() > options.geometric_tolerance.max(start.tolerance)
        || (chain_end - end.point).length() > options.geometric_tolerance.max(end.tolerance)
    {
        return Err(ExactLoopAssignmentError::InvalidInput);
    }
    let start_uv = surface
        .project(start.point, options.surface_tolerance)
        .map_err(|_| ExactLoopAssignmentError::IntersectionProjection)?;
    let end_uv = surface
        .project(end.point, options.surface_tolerance)
        .map_err(|_| ExactLoopAssignmentError::IntersectionProjection)?;
    anchor_chain_boundary(segments, end_uv, start_uv, options.parameter_tolerance)
}

fn anchor_chain_boundary(
    segments: &mut [OrientedPCurveSegment],
    traversal_start: [f32; 2],
    traversal_end: [f32; 2],
    tolerance: f32,
) -> Result<(), ExactLoopAssignmentError> {
    let (first_start, last_end) = {
        let first = segments
            .first()
            .ok_or(ExactLoopAssignmentError::InvalidInput)?;
        let last = segments
            .last()
            .ok_or(ExactLoopAssignmentError::InvalidInput)?;
        (
            traversal_endpoint(first, true)?,
            traversal_endpoint(last, false)?,
        )
    };
    let start_budget = parameter_distance(first_start, traversal_start).max(tolerance);
    let end_budget = parameter_distance(last_end, traversal_end).max(tolerance);
    if segments.len() == 1 {
        anchor_segment(
            &mut segments[0],
            traversal_start,
            traversal_end,
            start_budget.max(end_budget),
        )?;
    } else {
        let last_index = segments.len() - 1;
        let first_end = traversal_endpoint(&segments[0], false)?;
        anchor_segment(&mut segments[0], traversal_start, first_end, start_budget)?;
        let last_start = traversal_endpoint(&segments[last_index], true)?;
        anchor_segment(
            &mut segments[last_index],
            last_start,
            traversal_end,
            end_budget,
        )?;
    }
    Ok(())
}

fn anchor_segment(
    segment: &mut OrientedPCurveSegment,
    traversal_start: [f32; 2],
    traversal_end: [f32; 2],
    tolerance: f32,
) -> Result<(), ExactLoopAssignmentError> {
    let (canonical_start, canonical_end) = if segment.reversed {
        (traversal_end, traversal_start)
    } else {
        (traversal_start, traversal_end)
    };
    segment.curve = crate::exact_planar_pcurve::endpoint_anchor::anchor_parameter_endpoints(
        segment.curve.clone(),
        segment.parameter_range,
        canonical_start,
        canonical_end,
        tolerance,
    )
    .map_err(|_| ExactLoopAssignmentError::IntersectionProjection)?;
    Ok(())
}

fn traversal_endpoint(
    segment: &OrientedPCurveSegment,
    start: bool,
) -> Result<[f32; 2], ExactLoopAssignmentError> {
    let parameter = match (segment.reversed, start) {
        (false, true) | (true, false) => segment.parameter_range.0,
        (false, false) | (true, true) => segment.parameter_range.1,
    };
    segment
        .curve
        .evaluate(parameter)
        .map_err(|_| ExactLoopAssignmentError::IntersectionProjection)
}

fn parameter_distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}

fn boundary_path(
    topology: &BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    start: VertexId,
    end: VertexId,
) -> Result<Vec<OrientedPCurveSegment>, ExactLoopAssignmentError> {
    let loop_item = topology
        .loops
        .get(loop_id.0)
        .ok_or(ExactLoopAssignmentError::InvalidInput)?;
    let start_indices = loop_item
        .edges
        .iter()
        .enumerate()
        .filter_map(|(index, occurrence)| {
            endpoints(topology, *occurrence)
                .filter(|vertices| vertices.0 == start)
                .map(|_| index)
        })
        .collect::<Vec<_>>();
    if start_indices.len() != 1 {
        return Err(ExactLoopAssignmentError::InvalidInput);
    }
    let mut result = Vec::new();
    for offset in 0..loop_item.edges.len() {
        let index = (start_indices[0] + offset) % loop_item.edges.len();
        let occurrence = loop_item.edges[index];
        let pcurve = topology
            .pcurve(face_id, loop_id, index)
            .ok_or(ExactLoopAssignmentError::InvalidInput)?;
        result.push(OrientedPCurveSegment {
            curve: pcurve.curve.clone(),
            parameter_range: pcurve.parameter_range,
            reversed: occurrence.orientation == EdgeOrientation::Reversed,
        });
        if endpoints(topology, occurrence).is_some_and(|vertices| vertices.1 == end) {
            return Ok(result);
        }
    }
    Err(ExactLoopAssignmentError::InvalidInput)
}

fn endpoints(
    topology: &BRepTopology,
    occurrence: rcmg_topo::OrientedEdge,
) -> Option<(VertexId, VertexId)> {
    let edge = topology.edges.get(occurrence.edge_id.0)?;
    Some(match occurrence.orientation {
        EdgeOrientation::Forward => (edge.start_vertex, edge.end_vertex),
        EdgeOrientation::Reversed => (edge.end_vertex, edge.start_vertex),
    })
}
