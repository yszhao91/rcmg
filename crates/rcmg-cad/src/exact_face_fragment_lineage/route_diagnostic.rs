//! 面片谱系多候选路由的稳定结构化诊断。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{FaceId, ParameterFaceLocation, TessellatedParameterFace};

use crate::{FaceIntersectionChain, IntersectionEdgeId, IntersectionFaceRef};

/// 一个候选后代面对全部路由样本的分类计数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteCandidateDiagnostics {
    /// 当前候选后代面。
    pub face: FaceId,
    /// 严格位于候选面内部的样本数量。
    pub inside_samples: usize,
    /// 位于候选面边界容差带内的样本数量。
    pub boundary_samples: usize,
    /// 位于候选面外部的样本数量。
    pub outside_samples: usize,
}

/// 无法唯一确定后代面时的可重放路由上下文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmbiguousRouteDiagnostics {
    /// 交线图中的稳定来源面。
    pub source_face: IntersectionFaceRef,
    /// 构成交线链的权威图边。
    pub graph_edges: Vec<IntersectionEdgeId>,
    /// 仍然匹配的后代面及其分类计数。
    pub candidates: Vec<RouteCandidateDiagnostics>,
}

pub(super) fn build_ambiguous_route_diagnostics(
    source_face: IntersectionFaceRef,
    chain: &FaceIntersectionChain,
    candidates: &[FaceId],
    domains: &[(FaceId, TessellatedParameterFace)],
    samples: &[[f32; 2]],
    u_period: f32,
) -> AmbiguousRouteDiagnostics {
    let candidates = candidates
        .iter()
        .filter_map(|face| {
            let domain = domains
                .iter()
                .find_map(|(domain_face, domain)| (*domain_face == *face).then_some(domain))?;
            let mut diagnostic = RouteCandidateDiagnostics {
                face: *face,
                inside_samples: 0,
                boundary_samples: 0,
                outside_samples: 0,
            };
            for sample in samples {
                match domain.classify_periodic(*sample, u_period) {
                    ParameterFaceLocation::Inside => diagnostic.inside_samples += 1,
                    ParameterFaceLocation::Boundary => diagnostic.boundary_samples += 1,
                    ParameterFaceLocation::Outside => diagnostic.outside_samples += 1,
                }
            }
            Some(diagnostic)
        })
        .collect();
    AmbiguousRouteDiagnostics {
        source_face,
        graph_edges: chain
            .ordered_edges
            .iter()
            .map(|edge| edge.edge_id)
            .collect(),
        candidates,
    }
}
