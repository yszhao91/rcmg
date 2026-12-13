//! 面内开放交线链的边界锚定、B-Rep 实体化与事务式分裂。

extern crate alloc;

mod parameterized;
mod timing;
mod tolerance;

use alloc::vec::Vec;
use rcmg_topo::{AnchoredBoundaryPoint, BRepTopology, OpenFaceSplitResult};

use crate::{
    ExactAnalyticSurface, ExactIntersectionGraph, IntersectionEdgeId, IntersectionFaceRef,
    IntersectionMaterializeError, IntersectionMaterializeOptions, MaterializedIntersectionEdge,
    build_face_intersection_chain, exact_intersection_trim::FaceParameterization,
};

/// 开放链实体化和面分裂结果。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterializedOpenFaceSplit {
    /// 开放链拓扑分裂映射。
    pub split: OpenFaceSplitResult,
    /// 交线图边到新 B-Rep 边的映射。
    pub edges: Vec<MaterializedIntersectionEdge>,
    /// 链起点的边界锚定结果。
    pub start_anchor: AnchoredBoundaryPoint,
    /// 链终点的边界锚定结果。
    pub end_anchor: AnchoredBoundaryPoint,
}

/// 把属于一张面的开放交线子链实体化，并沿原外环边界拆分该面。
pub fn materialize_open_chain_on_face(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    graph_edges: &[IntersectionEdgeId],
    face_ref: IntersectionFaceRef,
    surface: ExactAnalyticSurface,
    second_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
    materialize_open_chain_impl(
        topology,
        graph,
        graph_edges,
        face_ref,
        FaceParameterization::analytic(surface),
        Some(second_inner_loops),
        options,
    )
}

/// 自动规划孔环归属后，把开放交线链实体化并分裂其来源面。
pub fn materialize_open_chain_on_face_auto(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    graph_edges: &[IntersectionEdgeId],
    face_ref: IntersectionFaceRef,
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
    materialize_open_chain_impl(
        topology,
        graph,
        graph_edges,
        face_ref,
        FaceParameterization::analytic(surface),
        None,
        options,
    )
}

fn materialize_open_chain_impl(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    graph_edges: &[IntersectionEdgeId],
    face_ref: IntersectionFaceRef,
    surface: FaceParameterization<'_>,
    supplied_second_inner_loops: Option<&[rcmg_topo::LoopId]>,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
    validate_options(options)?;
    let chain = build_face_intersection_chain(graph, face_ref, graph_edges)
        .map_err(|_| IntersectionMaterializeError::InvalidComponent)?;
    parameterized::materialize_open_face_chain(
        topology,
        graph,
        &chain,
        face_ref.face_id,
        surface,
        options,
        parameterized::OpenMaterializeMode::Atomic(supplied_second_inner_loops),
    )
    .and_then(parameterized::OpenFaceChange::into_split)
}

/// 在谱系路由指定的后代面上实体化开放链，并手工指定第二面孔环。
pub fn materialize_open_face_chain_on_face(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &crate::FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: ExactAnalyticSurface,
    second_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
    materialize_open_face_chain_on_face_parameterized(
        topology,
        graph,
        chain,
        target_face,
        FaceParameterization::analytic(surface),
        second_inner_loops,
        options,
    )
}

pub(crate) fn materialize_open_face_chain_on_face_parameterized(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &crate::FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    second_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
    parameterized::materialize_open_face_chain(
        topology,
        graph,
        chain,
        target_face,
        surface,
        options,
        parameterized::OpenMaterializeMode::Atomic(Some(second_inner_loops)),
    )
    .and_then(parameterized::OpenFaceChange::into_split)
}

/// 自动规划孔环归属，并在谱系路由指定的后代面上实体化开放链。
pub fn materialize_open_face_chain_on_face_auto(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &crate::FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
    materialize_open_face_chain_on_face_auto_parameterized(
        topology,
        graph,
        chain,
        target_face,
        FaceParameterization::analytic(surface),
        options,
    )
}

pub(crate) fn materialize_open_face_chain_on_face_auto_parameterized(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &crate::FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
    parameterized::materialize_open_face_chain(
        topology,
        graph,
        chain,
        target_face,
        surface,
        options,
        parameterized::OpenMaterializeMode::Atomic(None),
    )
    .and_then(parameterized::OpenFaceChange::into_split)
}

/// 操作数批量事务使用的延迟全局校验入口。
pub(crate) fn materialize_open_face_chain_on_face_auto_parameterized_batch(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &crate::FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<parameterized::OpenFaceChange, IntersectionMaterializeError> {
    parameterized::materialize_open_face_chain(
        topology,
        graph,
        chain,
        target_face,
        surface,
        options,
        parameterized::OpenMaterializeMode::Batch,
    )
}

fn validate_options(
    options: IntersectionMaterializeOptions,
) -> Result<(), IntersectionMaterializeError> {
    if options.geometric_tolerance.is_finite()
        && options.geometric_tolerance > 0.0
        && options.parameter_tolerance.is_finite()
        && options.parameter_tolerance > 0.0
        && options.surface_tolerance.is_finite()
        && options.surface_tolerance > 0.0
        && options.max_depth > 0
    {
        Ok(())
    } else {
        Err(IntersectionMaterializeError::InvalidOptions)
    }
}
