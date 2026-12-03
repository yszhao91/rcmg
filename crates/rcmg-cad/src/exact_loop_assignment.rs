//! 面分裂交线与原有孔环之间的参数域归属规划。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::{
    BRepTopology, ExactParameterFaceDomain, ExactParameterLoop, FaceId, LoopId,
    OrientedPCurveSegment, PCurveDomainError, PCurveDomainOptions, ParameterFaceLocation,
    PreparedParameterLoop,
};

use crate::{
    ExactAnalyticSurface, ExactIntersectionGraph, FaceIntersectionChain, IntersectionComponentKind,
    IntersectionMaterializeOptions, exact_intersection_curve_brep::brep_curve,
    exact_intersection_pcurve::projected_pcurve_parameterized,
    exact_intersection_trim::FaceParameterization,
};

/// 面分裂孔环归属规划错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactLoopAssignmentError {
    /// 面、链或选项无效。
    InvalidInput,
    /// 原面参数域无法构造。
    ParameterDomain(PCurveDomainError),
    /// 交线无法转换或投影为 p-curve。
    IntersectionProjection,
    /// 一个孔环位于分裂交线容差带上，归属不唯一。
    AmbiguousInnerLoop(LoopId),
}

impl fmt::Display for ExactLoopAssignmentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("面分裂孔环归属输入无效"),
            Self::ParameterDomain(error) => write!(formatter, "面分裂参数域无效: {error}"),
            Self::IntersectionProjection => formatter.write_str("面分裂交线无法生成参数曲线"),
            Self::AmbiguousInnerLoop(loop_id) => {
                write!(formatter, "孔环 {:?} 位于分裂交线容差带上", loop_id)
            }
        }
    }
}

/// 自动判断原面的哪些孔环位于闭合交线内部。
pub fn plan_closed_chain_inner_loops(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
    plan_closed_chain_inner_loops_on_face(
        topology,
        graph,
        chain,
        chain.face.face_id,
        surface,
        options,
    )
}

/// 自动判断原面的哪些孔环位于指定后代面上的闭合交线内部。
pub fn plan_closed_chain_inner_loops_on_face(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: FaceId,
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
    plan_closed_chain_inner_loops_on_face_parameterized(
        topology,
        graph,
        chain,
        target_face,
        FaceParameterization::analytic(surface),
        options,
    )
}

pub(crate) fn plan_closed_chain_inner_loops_on_face_parameterized(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: FaceId,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
    if chain.kind != IntersectionComponentKind::ClosedLoop
        || chain.ordered_edges.is_empty()
        || topology.faces.get(target_face.0).is_none()
        || !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || options.max_depth == 0
    {
        return Err(ExactLoopAssignmentError::InvalidInput);
    }
    let domain_options = PCurveDomainOptions {
        tolerance: options.parameter_tolerance,
        max_depth: options.max_depth,
    };
    let face = &topology.faces[target_face.0];
    if face.inner_loops.is_empty() {
        return Ok(Vec::new());
    }
    let face_domain = ExactParameterFaceDomain::from_topology(topology, target_face)
        .map_err(ExactLoopAssignmentError::ParameterDomain)?;
    if face_domain.holes.len() != face.inner_loops.len() {
        return Err(ExactLoopAssignmentError::InvalidInput);
    }
    let separator = ExactParameterLoop {
        segments: separator_segments(graph, chain, surface, options)?,
    };
    classify_inner_loops(
        &face.inner_loops,
        &face_domain.holes,
        &separator,
        surface.u_period(),
        domain_options,
    )
}

/// 把有向面交线链投影为保持链方向的 p-curve 段。
pub(crate) fn separator_segments(
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<OrientedPCurveSegment>, ExactLoopAssignmentError> {
    let mut segments = Vec::with_capacity(chain.ordered_edges.len());
    for ordered in &chain.ordered_edges {
        let edge = graph
            .edges
            .get(ordered.edge_id.0)
            .ok_or(ExactLoopAssignmentError::InvalidInput)?;
        let (curve, range) = brep_curve(&edge.curve, edge.parameter_range)
            .map_err(|_| ExactLoopAssignmentError::IntersectionProjection)?;
        let pcurve = projected_pcurve_parameterized(&curve, range, surface, options)
            .map_err(|_| ExactLoopAssignmentError::IntersectionProjection)?;
        segments.push(OrientedPCurveSegment {
            curve: pcurve,
            parameter_range: range,
            reversed: !ordered.forward,
        });
    }
    Ok(segments)
}

/// 按一个闭合参数边界完整分类原面孔环，禁止跨界孔环被静默归属。
pub(crate) fn classify_inner_loops(
    loop_ids: &[LoopId],
    holes: &[ExactParameterLoop],
    boundary: &ExactParameterLoop,
    u_period: f32,
    options: PCurveDomainOptions,
) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
    if loop_ids.len() != holes.len() {
        return Err(ExactLoopAssignmentError::InvalidInput);
    }
    let _trace = crate::exact_boolean_trace::stage("closed-loop-assignment");
    let boundary_points = boundary
        .tessellate_periodic(options, u_period)
        .map_err(ExactLoopAssignmentError::ParameterDomain)?;
    crate::exact_boolean_trace::data(format_args!(
        "closed-loop-assignment boundary_points={} holes={}",
        boundary_points.len(),
        holes.len()
    ));
    // 绑定实际离散点与原分类容差；不能使用采样阶段放宽后的容差替代。
    let prepared = PreparedParameterLoop::new(&boundary_points, u_period, options.tolerance);
    let mut captured = Vec::new();
    for (loop_id, hole) in loop_ids.iter().copied().zip(holes) {
        let points = hole
            .tessellate_periodic(options, u_period)
            .map_err(ExactLoopAssignmentError::ParameterDomain)?;
        let mut location = None;
        for point in points {
            let sample = prepared.classify(point);
            if sample == ParameterFaceLocation::Boundary
                || location.is_some_and(|previous| previous != sample)
            {
                return Err(ExactLoopAssignmentError::AmbiguousInnerLoop(loop_id));
            }
            location = Some(sample);
        }
        match location.ok_or(ExactLoopAssignmentError::InvalidInput)? {
            ParameterFaceLocation::Inside => captured.push(loop_id),
            ParameterFaceLocation::Outside => {}
            ParameterFaceLocation::Boundary => {
                return Err(ExactLoopAssignmentError::AmbiguousInnerLoop(loop_id));
            }
        }
    }
    Ok(captured)
}
