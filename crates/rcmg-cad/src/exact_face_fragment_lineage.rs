//! 原始交线面到连续分裂后面片的谱系和参数域路由。

mod boundary_partition;
pub(crate) use boundary_partition::merge_graph_refinements;
pub(crate) mod boundary_reuse;
pub(crate) use boundary_reuse::materialized_owner_refinement::refine_active_mappings;
mod boundary_intersection_diagnostic;
mod boundary_reuse_split_diagnostic;
mod whole_boundary_overlap_diagnostic;
pub(crate) use boundary_intersection_diagnostic::{
    BoundaryCurveEvaluationFailure, BoundaryCurveIntersectionLimit, BoundaryIntersectionContext,
};
mod error;
mod error_display;
mod graph_rebuild_diagnostic;
mod leaf_chain_partition;
mod route_diagnostic;
mod route_support;
pub use error::FaceFragmentLineageError;
pub(crate) use route_support::route_curve_kind;
use route_support::{build_domains, retain_containing, validate_route_input};

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{
    BRepTopology, EdgeId, ExactParameterFaceDomain, FaceId, PCurveDomainError, PCurveDomainOptions,
    ParameterFaceLocation, TessellatedParameterFace,
};

use crate::exact_intersection_materialize::IntersectionProjectionStage;
use crate::exact_intersection_trim::FaceParameterization;
use crate::{
    ExactAnalyticSurface, ExactIntersectionGraph, FaceIntersectionChain, IntersectionComponentKind,
    IntersectionFaceRef, IntersectionMaterializeError, IntersectionMaterializeOptions,
    IntersectionParentEdgeId, MaterializedIntersectionEdge,
    exact_intersection_curve_brep::brep_curve,
    exact_intersection_pcurve::projection_diagnostic,
    exact_numeric_tolerance::{
        certified_projection_residual_limit, certified_surface_projection_tolerance,
    },
};

pub use boundary_intersection_diagnostic::{
    BoundaryDomainSamplingDiagnostics, BoundaryIntersectionCurveSide,
    BoundaryIntersectionDiagnostics, BoundaryIntersectionLimitDiagnostics,
    BoundaryIntersectionLimitKind, BoundaryIntersectionStage, BoundaryPCurveCandidateDiagnostics,
    ParametricCurve2DKind,
};
pub use boundary_reuse_split_diagnostic::{
    BoundaryReuseDuplicateRule, BoundaryReuseSplitAdjacencyDiagnostics,
    BoundaryReuseSplitCandidateDiagnostics, BoundaryReuseSplitCertificateDiagnostics,
    BoundaryReuseSplitDiagnostics,
};
pub use graph_rebuild_diagnostic::{GraphRebuildDiagnostics, GraphRebuildFailureRule};
pub use route_diagnostic::{AmbiguousRouteDiagnostics, RouteCandidateDiagnostics};
pub use whole_boundary_overlap_diagnostic::{
    WholeBoundaryOverlapCandidateDiagnostics, WholeBoundaryOverlapDiagnostics,
    WholeBoundaryOverlapFailureRule,
};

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
            surface,
        )?;
        let mut candidates = self.descendants.clone();
        let mut route_samples = Vec::new();
        let mut sample_count = 0_usize;
        let mut outside_samples = 0_usize;
        for ordered in &chain.ordered_edges {
            let graph_edge = graph.edges.get(ordered.edge_id.0).ok_or_else(|| {
                route_support::invalid_input("route-edge-lookup", self, topology, graph, chain)
            })?;
            let (curve, range) = brep_curve(&graph_edge.curve, graph_edge.parameter_range)
                .map_err(|_| FaceFragmentLineageError::CurveConversion)?;
            for fraction in [0.211_324_87_f32, 0.5, 0.788_675_1] {
                let parameter = range.0 + (range.1 - range.0) * fraction;
                let point = rcmg_topo::evaluate_curve(&curve, parameter);
                let projection_tolerance =
                    certified_surface_projection_tolerance(point, options.surface_tolerance);
                let uv = surface.project(point, projection_tolerance).map_err(|_| {
                    FaceFragmentLineageError::ProjectionDiagnostic {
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
                    }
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
