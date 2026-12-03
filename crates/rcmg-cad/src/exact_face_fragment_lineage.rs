//! 原始交线面到连续分裂后面片的谱系和参数域路由。

mod boundary_partition;
pub(crate) use boundary_partition::merge_graph_refinements;
pub(crate) mod boundary_reuse;
pub(crate) use boundary_reuse::materialized_owner_refinement::refine_active_mappings;
mod boundary_intersection_diagnostic;
mod whole_boundary_overlap_diagnostic;
mod boundary_reuse_split_diagnostic;
pub(crate) use boundary_intersection_diagnostic::{
    BoundaryCurveEvaluationFailure, BoundaryCurveIntersectionLimit, BoundaryIntersectionContext,
};
mod leaf_chain_partition;
mod graph_rebuild_diagnostic;
mod route_diagnostic;

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::{
    BRepTopology, EdgeId, ExactParameterFaceDomain, FaceId, PCurveDomainError, PCurveDomainOptions,
    ParameterFaceLocation, TessellatedParameterFace,
};

use crate::{
    ExactAnalyticSurface, ExactIntersectionGraph, FaceIntersectionChain, IntersectionComponentKind,
    IntersectionFaceRef, IntersectionMaterializeError, IntersectionMaterializeOptions,
    IntersectionParentEdgeId,
    MaterializedIntersectionEdge, exact_intersection_curve_brep::brep_curve,
    exact_intersection_pcurve::projection_diagnostic,
    exact_numeric_tolerance::{
        certified_projection_residual_limit, certified_surface_projection_tolerance,
    },
};
use crate::exact_intersection_materialize::IntersectionProjectionStage;
use crate::exact_intersection_trim::FaceParameterization;

pub use boundary_intersection_diagnostic::{
    BoundaryDomainSamplingDiagnostics, BoundaryIntersectionCurveSide,
    BoundaryIntersectionDiagnostics, BoundaryIntersectionLimitDiagnostics,
    BoundaryIntersectionLimitKind, BoundaryIntersectionStage,
    BoundaryPCurveCandidateDiagnostics, ParametricCurve2DKind,
};
pub use whole_boundary_overlap_diagnostic::{
    WholeBoundaryOverlapCandidateDiagnostics, WholeBoundaryOverlapDiagnostics,
    WholeBoundaryOverlapFailureRule,
};
pub use boundary_reuse_split_diagnostic::{
    BoundaryReuseDuplicateRule, BoundaryReuseSplitAdjacencyDiagnostics,
    BoundaryReuseSplitCandidateDiagnostics, BoundaryReuseSplitCertificateDiagnostics,
    BoundaryReuseSplitDiagnostics,
};
pub use graph_rebuild_diagnostic::{GraphRebuildDiagnostics, GraphRebuildFailureRule};
pub use route_diagnostic::{AmbiguousRouteDiagnostics, RouteCandidateDiagnostics};

/// 一张原始操作数面当前拥有的全部后代面片。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceFragmentLineage {
    /// 交线图中的稳定来源面身份。
    pub source_face: IntersectionFaceRef,
    /// 当前仍有效的叶子面片。
    descendants: Vec<FaceId>,
}

impl FaceFragmentLineage {
    /// 以尚未分裂的来源面建立谱系。
    pub fn new(source_face: IntersectionFaceRef) -> Self {
        Self {
            source_face,
            descendants: alloc::vec![source_face.face_id],
        }
    }

    /// 返回确定排序的当前叶子面片。
    pub fn descendants(&self) -> &[FaceId] {
        &self.descendants
    }

    /// 用一次分裂产生的叶子面片替换被分裂的父面。
    pub fn replace_descendant(
        &mut self,
        parent: FaceId,
        children: &[FaceId],
    ) -> Result<(), FaceFragmentLineageError> {
        let index = self
            .descendants
            .iter()
            .position(|face| *face == parent)
            .ok_or(FaceFragmentLineageError::UnknownDescendant(parent))?;
        if children.len() < 2
            || !children.contains(&parent)
            || children.iter().enumerate().any(|(child_index, child)| {
                children[..child_index].contains(child)
                    || self
                        .descendants
                        .iter()
                        .enumerate()
                        .any(|(current_index, current)| current_index != index && current == child)
            })
        {
            return Err(FaceFragmentLineageError::InvalidReplacement);
        }
        self.descendants.remove(index);
        self.descendants.extend_from_slice(children);
        self.descendants.sort_by_key(|face| face.0);
        Ok(())
    }

    /// 把一条来源面交线链路由到唯一包含它的当前叶子面片。
    pub fn route_chain(
        &self,
        topology: &BRepTopology,
        graph: &ExactIntersectionGraph,
        chain: &FaceIntersectionChain,
        surface: ExactAnalyticSurface,
        options: IntersectionMaterializeOptions,
    ) -> Result<FaceId, FaceFragmentLineageError> {
        self.route_chain_parameterized(
            topology,
            graph,
            chain,
            FaceParameterization::analytic(surface),
            options,
        )
    }

    /// 使用原始 B-Rep 面参数语义把交线链路由到当前叶子。
    pub(crate) fn route_chain_parameterized(
        &self,
        topology: &BRepTopology,
        graph: &ExactIntersectionGraph,
        chain: &FaceIntersectionChain,
        surface: FaceParameterization<'_>,
        options: IntersectionMaterializeOptions,
    ) -> Result<FaceId, FaceFragmentLineageError> {
        validate_route_input(self, topology, graph, chain, options)?;
        let domains = build_domains(
            topology,
            &self.descendants,
            surface.u_period(),
            surface.domain_parameter_tolerance(
                options.parameter_tolerance,
                options.geometric_tolerance,
            ),
            options,
        )?;
        let mut candidates = self.descendants.clone();
        let mut route_samples = Vec::new();
        let mut sample_count = 0_usize;
        let mut outside_samples = 0_usize;
        for ordered in &chain.ordered_edges {
            let graph_edge = graph
                .edges
                .get(ordered.edge_id.0)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            let (curve, range) = brep_curve(&graph_edge.curve, graph_edge.parameter_range)
                .map_err(|_| FaceFragmentLineageError::CurveConversion)?;
            for fraction in [0.211_324_87_f32, 0.5, 0.788_675_1] {
                let parameter = range.0 + (range.1 - range.0) * fraction;
                let point = rcmg_topo::evaluate_curve(&curve, parameter);
                let projection_tolerance = certified_surface_projection_tolerance(
                    point,
                    options.surface_tolerance,
                );
                let uv = surface
                    .project(point, projection_tolerance)
                    .map_err(|_| FaceFragmentLineageError::ProjectionDiagnostic {
                        graph_edge: ordered.edge_id,
                        curve_kind: route_curve_kind(&curve),
                        surface_kind: surface.diagnostic_kind(),
                        range_bits: [range.0.to_bits(), range.1.to_bits()],
                        source: alloc::boxed::Box::new(projection_diagnostic(
                            IntersectionProjectionStage::CurveSampleInverse,
                            Some(parameter),
                            Some(point),
                            None,
                            projection_tolerance,
                        )),
                    })?;
                let evaluated = surface.evaluate(uv);
                let residual = (evaluated - point).length();
                let residual_limit = certified_projection_residual_limit(
                    point,
                    evaluated,
                    options.surface_tolerance,
                );
                if residual > residual_limit {
                    return Err(FaceFragmentLineageError::ProjectionDiagnostic {
                        graph_edge: ordered.edge_id,
                        curve_kind: route_curve_kind(&curve),
                        surface_kind: surface.diagnostic_kind(),
                        range_bits: [range.0.to_bits(), range.1.to_bits()],
                        source: alloc::boxed::Box::new(projection_diagnostic(
                            IntersectionProjectionStage::CurveSampleResidual,
                            Some(parameter),
                            Some(point),
                            Some(residual),
                            residual_limit,
                        )),
                    });
                }
                route_samples.push(uv);
                sample_count += 1;
                if !retain_containing(&mut candidates, &domains, uv, surface.u_period())? {
                    outside_samples += 1;
                }
            }
        }
        if outside_samples == sample_count {
            return Err(FaceFragmentLineageError::OutsideDescendants);
        }
        if outside_samples > 0 {
            return Err(FaceFragmentLineageError::CrossesDescendants);
        }
        match candidates.as_slice() {
            [face] => Ok(*face),
            [] => Err(FaceFragmentLineageError::CrossesDescendants),
            _ => Err(FaceFragmentLineageError::AmbiguousRouteDetailed(
                alloc::boxed::Box::new(route_diagnostic::build_ambiguous_route_diagnostics(
                    self.source_face,
                    chain,
                    &candidates,
                    &domains,
                    &route_samples,
                    surface.u_period(),
                )),
            )),
        }
    }

    /// 在当前叶子面实际参数边界处细分交线链及其边界来源图边。
    #[cfg(test)]
    pub(crate) fn refine_graph_for_chain(
        &self,
        topology: &BRepTopology,
        graph: &ExactIntersectionGraph,
        chain: &FaceIntersectionChain,
        surface: ExactAnalyticSurface,
        materialized_edges: &[MaterializedIntersectionEdge],
        options: IntersectionMaterializeOptions,
    ) -> Result<ExactIntersectionGraph, FaceFragmentLineageError> {
        self.refine_graph_for_chain_parameterized(
            topology,
            graph,
            chain,
            FaceParameterization::analytic(surface),
            materialized_edges,
            options,
        )
    }

    pub(crate) fn refine_graph_for_chain_parameterized(
        &self,
        topology: &BRepTopology,
        graph: &ExactIntersectionGraph,
        chain: &FaceIntersectionChain,
        surface: FaceParameterization<'_>,
        materialized_edges: &[MaterializedIntersectionEdge],
        options: IntersectionMaterializeOptions,
    ) -> Result<ExactIntersectionGraph, FaceFragmentLineageError> {
        validate_route_input(self, topology, graph, chain, options)?;
        boundary_partition::refine_graph_for_chain(
            self,
            topology,
            graph,
            chain,
            surface,
            materialized_edges,
            options,
        )
    }

    pub(crate) fn partition_chain_by_descendant_parameterized(
        &self,
        topology: &BRepTopology,
        graph: &ExactIntersectionGraph,
        chain: &FaceIntersectionChain,
        surface: FaceParameterization<'_>,
        options: IntersectionMaterializeOptions,
    ) -> Result<Vec<(FaceIntersectionChain, FaceId)>, FaceFragmentLineageError> {
        leaf_chain_partition::partition_chain_by_descendant(
            self, topology, graph, chain, surface, options,
        )
    }

    /// 认证并解析整段落在既有叶子边界上的交线，不执行重复面分裂。
    #[cfg(test)]
    pub(crate) fn resolve_boundary_reuse(
        &self,
        topology: &mut BRepTopology,
        graph: &ExactIntersectionGraph,
        chain: &FaceIntersectionChain,
        surface: ExactAnalyticSurface,
        materialized_edges: &mut [MaterializedIntersectionEdge],
        options: IntersectionMaterializeOptions,
    ) -> Result<BoundaryReuseResolution, FaceFragmentLineageError> {
        self.resolve_boundary_reuse_parameterized(
            topology,
            graph,
            chain,
            FaceParameterization::analytic(surface),
            materialized_edges,
            options,
        )
    }

    #[cfg(test)]
    pub(crate) fn resolve_boundary_reuse_parameterized(
        &self,
        topology: &mut BRepTopology,
        graph: &ExactIntersectionGraph,
        chain: &FaceIntersectionChain,
        surface: FaceParameterization<'_>,
        materialized_edges: &mut [MaterializedIntersectionEdge],
        options: IntersectionMaterializeOptions,
    ) -> Result<BoundaryReuseResolution, FaceFragmentLineageError> {
        boundary_reuse::resolve_boundary_reuse(
            self,
            topology,
            graph,
            chain,
            surface,
            materialized_edges,
            options,
        )
    }

}

/// 一条交线链的稳定来源面和当前实际目标面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutedFaceIntersectionChain {
    /// 输入链在批次中的索引。
    pub chain_index: usize,
    /// 交线图稳定来源面。
    pub source_face: IntersectionFaceRef,
    /// 当前应执行分裂的后代面。
    pub target_face: FaceId,
}

/// 叶子边界切分失败时保留的确定性诊断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundaryCutDiagnostics {
    /// 未被切开的权威父边。
    pub parent: IntersectionParentEdgeId,
    /// 当前处理的图边。
    pub graph_edge: crate::IntersectionEdgeId,
    /// 被检查的当前叶子边界数量。
    pub boundary_count: usize,
    /// 二维直接求交产生的候选数量。
    pub candidate_count: usize,
    /// 未通过三维来源残差的候选数量。
    pub residual_rejections: usize,
    /// 被拒绝候选中的最小三维残差位模式。
    pub minimum_residual_bits: Option<u32>,
    /// 最小残差候选可消费的累计坐标预算位模式。
    pub minimum_residual_budget_bits: Option<u32>,
    /// 最小残差候选对应的权威图边。
    pub minimum_residual_graph_edge: Option<crate::IntersectionEdgeId>,
    /// 最小残差候选对应的 B-Rep 边。
    pub minimum_residual_boundary_edge: Option<EdgeId>,
    /// 最小残差候选的图曲线参数位模式。
    pub minimum_residual_graph_parameter_bits: Option<u32>,
    /// 最小残差候选的边界曲线参数位模式。
    pub minimum_residual_boundary_parameter_bits: Option<u32>,
    /// 仅落在当前图边端点、无需再次切分的候选数量。
    pub endpoint_candidates: usize,
    /// 链内部样本至少落入一个叶子面内部的数量。
    pub inside_samples: usize,
    /// 链内部样本仅落在叶子边界容差带内的数量。
    pub boundary_samples: usize,
    /// 链内部样本不属于任何当前叶子参数域的数量。
    pub outside_samples: usize,
}

/// 边界复用与普通物化共同使用唯一权威映射，不维护平行协议。
pub type CertifiedBoundaryReuse = crate::MaterializedIntersectionEdge;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum BoundaryReuseResolution {
    NoCertifiedOverlap(alloc::boxed::Box<WholeBoundaryOverlapDiagnostics>),
    RefinedGraph(ExactIntersectionGraph),
    PartitionChain,
    Reused(Vec<CertifiedBoundaryReuse>),
}

/// 面片谱系维护或路由错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaceFragmentLineageError {
    /// 拓扑、交线图、链或选项无效。
    InvalidInput,
    /// 待替换面不是当前叶子。
    UnknownDescendant(FaceId),
    /// 分裂替换集合缺少父面、子面不足或包含重复项。
    InvalidReplacement,
    /// 分支或退化交线链不能直接分裂面。
    UnsupportedChainKind,
    /// 后代面参数域构造失败。
    ParameterDomain(FaceId, PCurveDomainError),
    /// 解析交线不能转换为 B-Rep 曲线。
    CurveConversion,
    /// 三维交线样本不能投影到来源曲面。
    Projection,
    /// 投影失败并保留图边及底层确定性数值诊断。
    ProjectionDiagnostic {
        /// 失败的权威交线图边。
        graph_edge: crate::IntersectionEdgeId,
        /// 转换后的三维交线类型。
        curve_kind: &'static str,
        /// 保留原始 B-Rep 参数语义的曲面类型。
        surface_kind: &'static str,
        /// 三维交线原生参数区间位模式。
        range_bits: [u32; 2],
        /// p-curve 投影器保留的原始失败原因。
        source: alloc::boxed::Box<IntersectionMaterializeError>,
    },
    /// 交线样本跨越多个现有后代面，必须先在旧边界处分段。
    CrossesDescendants,
    /// 交线的全部内部样本均位于当前操作数叶子参数域之外。
    OutsideDescendants,
    /// 已细分链中的具体图边仍跨越多个后代面。
    PartitionEdgeCrossesDescendants(crate::IntersectionEdgeId),
    /// 多个后代面同时包含整条链，谱系或容差存在歧义。
    AmbiguousRoute,
    /// 多个后代面同时包含整条链，并保留候选分类证据。
    AmbiguousRouteDetailed(alloc::boxed::Box<AmbiguousRouteDiagnostics>),
    /// 缺少具体曲线对上下文的参数曲线求值失败。
    BoundaryIntersection,
    /// 叶子面边界参数曲线求值失败及其可重放上下文。
    BoundaryIntersectionDetailed(BoundaryIntersectionDiagnostics),
    /// 来源参数曲线尚未进入具体边界求交即在叶子面域分类阶段求值失败。
    BoundaryDomainSamplingDetailed(alloc::boxed::Box<BoundaryDomainSamplingDiagnostics>),
    /// 叶子面边界参数曲线求交超过确定性预算。
    BoundaryIntersectionLimit,
    /// 叶子面边界参数曲线求交预算及其稳定计数上下文。
    BoundaryIntersectionLimitDetailed(BoundaryIntersectionLimitDiagnostics),
    /// 叶子边界切分后的交线图违反重建协议。
    GraphRebuild(GraphRebuildDiagnostics),
    /// 当前叶子边界缺少可供直接求交的精确 p-curve。
    MissingBoundaryPcurve(EdgeId),
    /// 参数交点未通过来源与边界三维曲线残差认证。
    BoundaryResidual,
    /// 跨叶子图边没有找到可认证的内部边界切点。
    MissingBoundaryCut(alloc::boxed::Box<BoundaryCutDiagnostics>),
    /// 已细分 strand 无法按当前叶子面重新组成连续局部链。
    ChainPartition(crate::FaceIntersectionChainError),
    /// 同一图边区间同时匹配多个叶子边界，不能确定性复用。
    AmbiguousBoundaryReuse(crate::IntersectionEdgeId),
    /// 不同 B-Rep 边对同一图区间提供了重叠证书。
    AmbiguousBoundaryReuseDetailed {
        /// 权威图边。
        graph_edge: crate::IntersectionEdgeId,
        /// 第一条候选 B-Rep 边。
        first_brep_edge: EdgeId,
        /// 第二条候选 B-Rep 边。
        second_brep_edge: EdgeId,
        /// 第一条候选所属叶子面。
        first_leaf_face: FaceId,
        /// 第二条候选所属叶子面。
        second_leaf_face: FaceId,
        /// 第一条图子区间位模式。
        first_graph_range_bits: [u32; 2],
        /// 第二条图子区间位模式。
        second_graph_range_bits: [u32; 2],
    },
    /// 复用区间未通过三维权威曲线残差认证。
    BoundaryReuseResidual {
        /// 权威交线图边。
        graph_edge: crate::IntersectionEdgeId,
        /// 尝试复用的 B-Rep 边。
        brep_edge: rcmg_topo::EdgeId,
        /// 未通过认证的拓扑顶点。
        vertex: rcmg_topo::VertexId,
        /// 图边端点参数位模式。
        graph_parameter_bits: u32,
        /// 三维端点残差位模式。
        residual_bits: u32,
        /// 可消费的累计容差预算位模式。
        budget_bits: u32,
        /// 图区间是否反向映射到 B-Rep 区间。
        reversed: bool,
    },
    /// 叶子切点、边界复用和链分区均未完成跨后代路由。
    BoundaryRoutingUnresolved {
        /// 原始叶子边界切点诊断。
        cut: alloc::boxed::Box<BoundaryCutDiagnostics>,
        /// 整段边界复用诊断。
        overlap: alloc::boxed::Box<WholeBoundaryOverlapDiagnostics>,
        /// 分区成功时得到的局部链数量；`None` 表示分区仍跨越后代。
        partitioned_chain_count: Option<usize>,
        /// 分区失败时仍跨越后代面的具体图边。
        partition_graph_edge: Option<crate::IntersectionEdgeId>,
    },
    /// 整段位于叶子边界附近，但所有候选均未通过边界复用证书。
    WholeBoundaryOverlapFailed(alloc::boxed::Box<WholeBoundaryOverlapDiagnostics>),
    /// 为隔离部分重叠区间而分裂 B-Rep 边失败。
    BoundaryReuseSplit(rcmg_topo::EdgeSplitError),
    /// 边界复用切边失败及其全部候选和来源证书。
    BoundaryReuseSplitDetailed(BoundaryReuseSplitDiagnostics),
    /// 切边后无法将认证区间唯一映射到一个实体子边。
    BoundaryReuseChildRemap {
        /// 切分前的 B-Rep 边。
        brep_edge: EdgeId,
        /// 认证请求区间的位模式。
        requested_range_bits: [u32; 2],
        /// 切分产生的全部候选子边区间位模式。
        candidate_range_bits: Vec<[u32; 2]>,
    },
    /// 权威交线图重建失败。
    Graph(crate::IntersectionGraphError),
}

impl fmt::Display for FaceFragmentLineageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("面片谱系路由输入无效"),
            Self::UnknownDescendant(face) => write!(formatter, "面 {:?} 不是当前谱系叶子", face),
            Self::InvalidReplacement => formatter.write_str("面片谱系替换集合无效"),
            Self::UnsupportedChainKind => formatter.write_str("分支或退化交线链不能直接路由"),
            Self::ParameterDomain(face, error) => {
                write!(formatter, "面 {:?} 参数域无效: {error}", face)
            }
            Self::CurveConversion => formatter.write_str("谱系路由无法转换解析交线"),
            Self::Projection => formatter.write_str("谱系路由无法投影交线样本"),
            Self::ProjectionDiagnostic {
                graph_edge,
                curve_kind,
                surface_kind,
                range_bits,
                source,
            } => {
                write!(
                    formatter,
                    "谱系路由图边 {graph_edge:?} 投影失败: curve={curve_kind}, surface={surface_kind}, range=({:?}, {:?}): {source}",
                    f32::from_bits(range_bits[0]),
                    f32::from_bits(range_bits[1]),
                )
            }
            Self::CrossesDescendants => formatter.write_str("交线链跨越多个后代面，必须先分段"),
            Self::OutsideDescendants => formatter.write_str("交线链位于当前操作数叶子参数域之外"),
            Self::PartitionEdgeCrossesDescendants(edge) => {
                write!(formatter, "已细分交线图边 {edge:?} 仍跨越多个后代面")
            }
            Self::AmbiguousRoute => formatter.write_str("交线链同时归属于多个后代面"),
            Self::AmbiguousRouteDetailed(diagnostic) => write!(
                formatter,
                "交线链同时归属于多个后代面: source={:?}, graph_edges={:?}, candidates={:?}",
                diagnostic.source_face,
                diagnostic.graph_edges,
                diagnostic.candidates,
            ),
            Self::BoundaryIntersection => formatter.write_str("叶子面边界参数曲线求交失败"),
            Self::BoundaryIntersectionDetailed(diagnostic) => write!(
                formatter,
                "叶子面边界参数曲线求交失败: graph_edge={:?}, boundary_edge={:?}, first={:?} ({}, {}), second={:?} ({}, {}), period={}, side={:?}, stage={:?}, parameter={}, seam_reference={:?}, error={}",
                diagnostic.graph_edge,
                diagnostic.boundary_edge,
                diagnostic.first_kind,
                f32::from_bits(diagnostic.first_range_bits[0]),
                f32::from_bits(diagnostic.first_range_bits[1]),
                diagnostic.second_kind,
                f32::from_bits(diagnostic.second_range_bits[0]),
                f32::from_bits(diagnostic.second_range_bits[1]),
                f32::from_bits(diagnostic.period_bits),
                diagnostic.side,
                diagnostic.stage,
                f32::from_bits(diagnostic.parameter_bits),
                diagnostic.seam_reference_bits.map(f32::from_bits),
                diagnostic.error,
            ),
            Self::BoundaryDomainSamplingDetailed(diagnostic) => write!(
                formatter,
                "叶子面边界参数曲线求交失败: graph_edge={:?}, parent={:?}, strand={:?}, source_name={:?}, source={:?}, source_range=({}, {}), source_native={:?}, boundary=None, boundary_candidates={:?}, period={}, stage={:?}, parameter={}, source_range_bits={:?}, source_native_bits={:?}, error={:?}",
                diagnostic.graph_edge,
                diagnostic.parent_edge,
                diagnostic.strand_id,
                diagnostic.source_name,
                diagnostic.source_kind,
                f32::from_bits(diagnostic.source_range_bits[0]),
                f32::from_bits(diagnostic.source_range_bits[1]),
                diagnostic.source_native_domain_bits.map(|range| [
                    f32::from_bits(range[0]),
                    f32::from_bits(range[1]),
                ]),
                diagnostic.boundary_candidates,
                f32::from_bits(diagnostic.period_bits),
                diagnostic.stage,
                f32::from_bits(diagnostic.parameter_bits),
                diagnostic.source_range_bits,
                diagnostic.source_native_domain_bits,
                diagnostic.error,
            ),
            Self::BoundaryIntersectionLimit => {
                formatter.write_str("叶子面边界参数曲线求交超过确定性预算")
            }
            Self::BoundaryIntersectionLimitDetailed(diagnostic) => write!(
                formatter,
                "叶子面边界参数曲线求交超过确定性预算: graph_edge={:?}, boundary_edge={:?}, first={:?}/{} samples, second={:?}/{} samples, kind={:?}, candidate_pairs={}, budget={}",
                diagnostic.graph_edge,
                diagnostic.boundary_edge,
                diagnostic.first_kind,
                diagnostic.first_samples,
                diagnostic.second_kind,
                diagnostic.second_samples,
                diagnostic.kind,
                diagnostic.candidate_pairs,
                diagnostic.budget,
            ),
            Self::GraphRebuild(diagnostic) => write!(
                formatter,
                "叶子边界细分后的交线图无效: source_edge={:?}, range=({}, {}), native_domain={:?}, reversed={}, source_name={:?}, strand={:?}, parent={:?}, rule={:?}, graph_error={}",
                diagnostic.source_edge,
                f32::from_bits(diagnostic.graph_range_bits[0]),
                f32::from_bits(diagnostic.graph_range_bits[1]),
                diagnostic.curve_native_domain_bits.map(|domain| [
                    f32::from_bits(domain[0]),
                    f32::from_bits(domain[1]),
                ]),
                diagnostic.reversed,
                diagnostic.source_name,
                diagnostic.strand_id,
                diagnostic.parent_edge,
                diagnostic.rule,
                diagnostic.graph_error,
            ),
            Self::MissingBoundaryPcurve(edge) => {
                write!(formatter, "叶子面边界 {edge:?} 缺少精确 p-curve")
            }
            Self::BoundaryResidual => formatter.write_str("叶子面边界交点未通过三维残差认证"),
            Self::MissingBoundaryCut(diagnostic) => {
                write!(
                    formatter,
                    "父交线边 {:?}/图边 {:?} 没有内部叶子边界切点（边界 {}，候选 {}，残差拒绝 {}，端点候选 {}，域样本 inside/boundary/outside={}/{}/{}）",
                    diagnostic.parent,
                    diagnostic.graph_edge,
                    diagnostic.boundary_count,
                    diagnostic.candidate_count,
                    diagnostic.residual_rejections,
                    diagnostic.endpoint_candidates,
                    diagnostic.inside_samples,
                    diagnostic.boundary_samples,
                    diagnostic.outside_samples,
                )
            }
            Self::ChainPartition(error) => write!(formatter, "叶子局部交线链重组失败: {error}"),
            Self::AmbiguousBoundaryReuse(edge) => {
                write!(formatter, "图边 {edge:?} 同时匹配多个叶子边界，拒绝歧义复用")
            }
            Self::AmbiguousBoundaryReuseDetailed {
                graph_edge,
                first_brep_edge,
                second_brep_edge,
                first_leaf_face,
                second_leaf_face,
                first_graph_range_bits,
                second_graph_range_bits,
            } => write!(
                formatter,
                "图边 {graph_edge:?} 同时匹配不同叶子边界: first={first_brep_edge:?}/{first_leaf_face:?}@({}, {}), second={second_brep_edge:?}/{second_leaf_face:?}@({}, {})",
                f32::from_bits(first_graph_range_bits[0]),
                f32::from_bits(first_graph_range_bits[1]),
                f32::from_bits(second_graph_range_bits[0]),
                f32::from_bits(second_graph_range_bits[1]),
            ),
            Self::BoundaryReuseResidual {
                graph_edge,
                brep_edge,
                vertex,
                graph_parameter_bits,
                residual_bits,
                budget_bits,
                reversed,
            } => write!(
                formatter,
                "边界复用端点未通过三维残差认证: graph_edge={graph_edge:?}, brep_edge={brep_edge:?}, vertex={vertex:?}, graph_parameter={}, residual={}, budget={}, reversed={reversed}",
                f32::from_bits(*graph_parameter_bits),
                f32::from_bits(*residual_bits),
                f32::from_bits(*budget_bits),
            ),
            Self::WholeBoundaryOverlapFailed(diagnostic) => write!(
                formatter,
                "整段叶子边界重合未通过认证: source_face={:?}, candidate_count={}, diagnostic_samples={:?}",
                diagnostic.source_face,
                diagnostic.candidate_count,
                diagnostic.candidates,
            ),
            Self::BoundaryRoutingUnresolved {
                cut,
                overlap,
                partitioned_chain_count,
                partition_graph_edge,
            } => write!(
                formatter,
                "叶子边界路由未收敛: parent={:?}, graph_edge={:?}, boundary_count={}, intersection_candidates={}, residual_rejections={}, minimum_residual={:?}/budget={:?}, minimum_residual_witness={:?}/{:?}@{:?}/{:?}, endpoint_candidates={}, domain_samples={}/{}/{}, overlap_candidates={}, overlap_samples={:?}, partitioned_chain_count={:?}, partition_graph_edge={:?}",
                cut.parent,
                cut.graph_edge,
                cut.boundary_count,
                cut.candidate_count,
                cut.residual_rejections,
                cut.minimum_residual_bits.map(f32::from_bits),
                cut.minimum_residual_budget_bits.map(f32::from_bits),
                cut.minimum_residual_graph_edge,
                cut.minimum_residual_boundary_edge,
                cut.minimum_residual_graph_parameter_bits.map(f32::from_bits),
                cut.minimum_residual_boundary_parameter_bits.map(f32::from_bits),
                cut.endpoint_candidates,
                cut.inside_samples,
                cut.boundary_samples,
                cut.outside_samples,
                overlap.candidate_count,
                overlap
                    .candidates
                    .iter()
                    .filter(|candidate| {
                        cut.minimum_residual_graph_edge == Some(candidate.graph_edge)
                            || cut.minimum_residual_boundary_edge == Some(candidate.brep_edge)
                    })
                    .take(8)
                    .collect::<Vec<_>>(),
                partitioned_chain_count,
                partition_graph_edge,
            ),
            Self::BoundaryReuseSplit(error) => write!(formatter, "边界复用拓扑切边失败: {error}"),
            Self::BoundaryReuseSplitDetailed(diagnostic) => write!(
                formatter,
                "边界复用拓扑切边失败: edge={:?}, edge_range=({}, {}), candidates={:?}, adjacent={:?}, matched_rule={:?}, error={}",
                diagnostic.brep_edge,
                f32::from_bits(diagnostic.edge_range_bits[0]),
                f32::from_bits(diagnostic.edge_range_bits[1]),
                diagnostic.candidates,
                diagnostic.adjacent,
                diagnostic.matched_rule,
                diagnostic.error,
            ),
            Self::BoundaryReuseChildRemap {
                brep_edge,
                requested_range_bits,
                candidate_range_bits,
            } => write!(
                formatter,
                "边界复用切边后的区间映射不唯一: edge={brep_edge:?}, requested=({}, {}), candidates={:?}",
                f32::from_bits(requested_range_bits[0]),
                f32::from_bits(requested_range_bits[1]),
                candidate_range_bits
                    .iter()
                    .map(|range| [f32::from_bits(range[0]), f32::from_bits(range[1])])
                    .collect::<Vec<_>>(),
            ),
            Self::Graph(error) => write!(formatter, "叶子边界细分后的交线图无效: {error}"),
        }
    }
}

pub(crate) const fn route_curve_kind(curve: &rcmg_topo::CurveGeometry) -> &'static str {
    match curve {
        rcmg_topo::CurveGeometry::Line { .. } => "line",
        rcmg_topo::CurveGeometry::Arc { .. } => "arc",
        rcmg_topo::CurveGeometry::CircularArc { .. } => "circular-arc",
        rcmg_topo::CurveGeometry::Nurbs(_) => "nurbs",
        rcmg_topo::CurveGeometry::SweepRail { .. } => "sweep-rail",
        rcmg_topo::CurveGeometry::LoftRail { .. } => "loft-rail",
    }
}

fn validate_route_input(
    lineage: &FaceFragmentLineage,
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    options: IntersectionMaterializeOptions,
) -> Result<(), FaceFragmentLineageError> {
    if chain.face != lineage.source_face
        || chain.ordered_edges.is_empty()
        || !matches!(
            chain.kind,
            IntersectionComponentKind::ClosedLoop | IntersectionComponentKind::OpenChain
        )
        || lineage.descendants.is_empty()
        || lineage
            .descendants
            .iter()
            .any(|face| topology.faces.get(face.0).is_none())
        || graph.validate().is_err()
        || !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || !options.surface_tolerance.is_finite()
        || options.surface_tolerance <= 0.0
        || options.max_depth == 0
    {
        return Err(
            if matches!(
                chain.kind,
                IntersectionComponentKind::Junction | IntersectionComponentKind::Degenerate
            ) {
                FaceFragmentLineageError::UnsupportedChainKind
            } else {
                FaceFragmentLineageError::InvalidInput
            },
        );
    }
    Ok(())
}

fn build_domains(
    topology: &BRepTopology,
    descendants: &[FaceId],
    u_period: f32,
    parameter_tolerance: f32,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<(FaceId, TessellatedParameterFace)>, FaceFragmentLineageError> {
    let domain_options = PCurveDomainOptions {
        tolerance: parameter_tolerance,
        max_depth: options.max_depth,
    };
    descendants
        .iter()
        .copied()
        .map(|face| {
            let domain = ExactParameterFaceDomain::from_topology(topology, face)
                .and_then(|domain| {
                    domain.tessellate_periodic(domain_options, u_period)
                })
                .map_err(|error| FaceFragmentLineageError::ParameterDomain(face, error))?;
            Ok((face, domain))
        })
        .collect()
}

fn retain_containing(
    candidates: &mut Vec<FaceId>,
    domains: &[(FaceId, TessellatedParameterFace)],
    uv: [f32; 2],
    u_period: f32,
) -> Result<bool, FaceFragmentLineageError> {
    let inside = domains
        .iter()
        .filter_map(|(face, domain)| {
            (domain.classify_periodic(uv, u_period) == ParameterFaceLocation::Inside)
                .then_some(*face)
        })
        .collect::<Vec<_>>();
    let containing = if inside.is_empty() {
        domains
            .iter()
            .filter_map(|(face, domain)| {
                (domain.classify_periodic(uv, u_period) == ParameterFaceLocation::Boundary)
                    .then_some(*face)
            })
            .collect::<Vec<_>>()
    } else {
        inside
    };
    if containing.is_empty() {
        return Ok(false);
    }
    candidates.retain(|face| containing.contains(face));
    if candidates.is_empty() {
        return Err(FaceFragmentLineageError::CrossesDescendants);
    }
    Ok(true)
}
