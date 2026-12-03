//! B-Rep 边界复用切分失败的证书化诊断。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, EdgeId, EdgeSplitError, EdgeSplitPoint};

use super::CertifiedBoundaryReuse;
use crate::{IntersectionEdgeId, IntersectionFaceRef, IntersectionParentEdgeId, IntersectionStrandId};

/// 相邻切分候选命中的重复判定规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryReuseDuplicateRule {
    /// 参数位模式完全相同。
    ExactParameter,
    /// 两个候选的三维点在几何容差内重合。
    GeometricCoincidence,
    /// 旧实现把无量纲参数分数与几何容差比较。
    MixedUnitNormalizedParameterTolerance,
    /// 底层错误不对应任一可重放的相邻候选规则。
    None,
}

/// 一个切分参数背后的权威复用证书。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundaryReuseSplitCertificateDiagnostics {
    /// 权威交线图边。
    pub graph_edge: IntersectionEdgeId,
    /// 图边有效子区间。
    pub graph_subrange_bits: [u32; 2],
    /// arrangement 前父边。
    pub parent_edge: IntersectionParentEdgeId,
    /// 连续 strand 身份。
    pub strand_id: IntersectionStrandId,
    /// 当前操作数来源面。
    pub source_face: IntersectionFaceRef,
    /// 实际叶子面。
    pub leaf_face: rcmg_topo::FaceId,
    /// 参数来自 B-Rep 子区间起点还是终点。
    pub endpoint: u8,
}

/// 一个归并前的 B-Rep 边切分候选。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryReuseSplitCandidateDiagnostics {
    /// B-Rep 原生参数位模式。
    pub parameter_bits: u32,
    /// 三维切点坐标位模式。
    pub point_bits: [u32; 3],
    /// 对该候选有贡献的全部来源证书。
    pub certificates: Vec<BoundaryReuseSplitCertificateDiagnostics>,
}

/// 排序后两个相邻候选的尺度证据。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundaryReuseSplitAdjacencyDiagnostics {
    /// 左候选参数位模式。
    pub first_parameter_bits: u32,
    /// 右候选参数位模式。
    pub second_parameter_bits: u32,
    /// 原生参数差位模式。
    pub parameter_delta_bits: u32,
    /// 相对原边跨度的无量纲参数差位模式。
    pub normalized_delta_bits: u32,
    /// 两个三维候选点距离位模式。
    pub point_distance_bits: u32,
    /// 该相邻对命中的重复规则。
    pub rule: BoundaryReuseDuplicateRule,
}

/// 一次边界复用切边失败的完整、确定性诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryReuseSplitDiagnostics {
    /// 待切分 B-Rep 边。
    pub brep_edge: EdgeId,
    /// 原边参数范围位模式。
    pub edge_range_bits: [u32; 2],
    /// 按参数排序后的全部候选及其来源证书。
    pub candidates: Vec<BoundaryReuseSplitCandidateDiagnostics>,
    /// 所有排序相邻候选的尺度证据。
    pub adjacent: Vec<BoundaryReuseSplitAdjacencyDiagnostics>,
    /// 导致底层失败的首个重复规则。
    pub matched_rule: BoundaryReuseDuplicateRule,
    /// 底层切边错误。
    pub error: EdgeSplitError,
}

pub(crate) fn diagnose_boundary_reuse_split(
    topology: &BRepTopology,
    edge_id: EdgeId,
    split_points: &[EdgeSplitPoint],
    records: &[CertifiedBoundaryReuse],
    tolerance: f32,
    error: EdgeSplitError,
) -> BoundaryReuseSplitDiagnostics {
    let edge = topology.edges.get(edge_id.0);
    let edge_range = edge.map_or((f32::NAN, f32::NAN), |item| item.parameter_range);
    let span = edge_range.1 - edge_range.0;
    let mut ordered = split_points.to_vec();
    ordered.sort_by(|first, second| first.parameter.total_cmp(&second.parameter));
    let candidates = ordered
        .iter()
        .map(|candidate| BoundaryReuseSplitCandidateDiagnostics {
            parameter_bits: candidate.parameter.to_bits(),
            point_bits: [
                candidate.point.x.to_bits(),
                candidate.point.y.to_bits(),
                candidate.point.z.to_bits(),
            ],
            certificates: certificates_for(topology, edge_id, candidate, records, tolerance),
        })
        .collect();
    let adjacent = ordered
        .windows(2)
        .map(|pair| {
            let parameter_delta = (pair[1].parameter - pair[0].parameter).abs();
            let normalized_delta = parameter_delta / span.abs();
            let point_distance = (pair[1].point - pair[0].point).length();
            let rule = duplicate_rule(
                pair[0],
                pair[1],
                normalized_delta,
                point_distance,
                tolerance,
            );
            BoundaryReuseSplitAdjacencyDiagnostics {
                first_parameter_bits: pair[0].parameter.to_bits(),
                second_parameter_bits: pair[1].parameter.to_bits(),
                parameter_delta_bits: parameter_delta.to_bits(),
                normalized_delta_bits: normalized_delta.to_bits(),
                point_distance_bits: point_distance.to_bits(),
                rule,
            }
        })
        .collect::<Vec<_>>();
    let matched_rule = adjacent
        .iter()
        .map(|item| item.rule)
        .find(|rule| *rule != BoundaryReuseDuplicateRule::None)
        .unwrap_or(BoundaryReuseDuplicateRule::None);
    BoundaryReuseSplitDiagnostics {
        brep_edge: edge_id,
        edge_range_bits: [edge_range.0.to_bits(), edge_range.1.to_bits()],
        candidates,
        adjacent,
        matched_rule,
        error,
    }
}

fn certificates_for(
    topology: &BRepTopology,
    edge_id: EdgeId,
    candidate: &EdgeSplitPoint,
    records: &[CertifiedBoundaryReuse],
    tolerance: f32,
) -> Vec<BoundaryReuseSplitCertificateDiagnostics> {
    let Some(edge) = topology.edges.get(edge_id.0) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for record in records.iter().filter(|record| record.brep_edge == edge_id) {
        for (endpoint, parameter) in [record.brep_subrange.0, record.brep_subrange.1]
            .into_iter()
            .enumerate()
        {
            let point = rcmg_topo::evaluate_curve(&edge.curve, parameter);
            if (point - candidate.point).length() <= tolerance {
                result.push(BoundaryReuseSplitCertificateDiagnostics {
                    graph_edge: record.graph_edge,
                    graph_subrange_bits: [
                        record.graph_subrange.0.to_bits(),
                        record.graph_subrange.1.to_bits(),
                    ],
                    parent_edge: record.parent_edge,
                    strand_id: record.strand_id,
                    source_face: record.source_face,
                    leaf_face: record.leaf_face,
                    endpoint: endpoint as u8,
                });
            }
        }
    }
    result
}

fn duplicate_rule(
    first: EdgeSplitPoint,
    second: EdgeSplitPoint,
    normalized_delta: f32,
    point_distance: f32,
    tolerance: f32,
) -> BoundaryReuseDuplicateRule {
    if first.parameter.to_bits() == second.parameter.to_bits() {
        BoundaryReuseDuplicateRule::ExactParameter
    } else if point_distance <= tolerance {
        BoundaryReuseDuplicateRule::GeometricCoincidence
    } else if normalized_delta <= tolerance {
        BoundaryReuseDuplicateRule::MixedUnitNormalizedParameterTolerance
    } else {
        BoundaryReuseDuplicateRule::None
    }
}
