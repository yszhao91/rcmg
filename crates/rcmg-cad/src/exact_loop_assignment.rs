//! 面分裂交线与原有孔环之间的参数域归属规划。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::{
    BRepTopology, ExactParameterLoop, FaceId, LoopId, OrientedPCurveSegment, PCurveDomainError,
    PCurveDomainOptions,
};

use rcmg_topo::pcurve_domain::{ParameterBoundaryAssignmentError, assign_face_inner_boundaries};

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
    let separator = ExactParameterLoop {
        segments: separator_segments(graph, chain, surface, options)?,
    };
    let _trace = crate::exact_boolean_trace::stage("closed-loop-assignment");
    assign_face_inner_boundaries(
        topology,
        target_face,
        &separator,
        surface.u_period(),
        domain_options,
    )
    .map_err(ExactLoopAssignmentError::from)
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

// CAD错误保留交线投影语义；公共内边界分类的具体原因由Topo传入。
impl From<ParameterBoundaryAssignmentError> for ExactLoopAssignmentError {
    fn from(error: ParameterBoundaryAssignmentError) -> Self {
        match error {
            ParameterBoundaryAssignmentError::Domain(error) => Self::ParameterDomain(error),
            ParameterBoundaryAssignmentError::Ambiguous(id) => Self::AmbiguousInnerLoop(id),
        }
    }
}
