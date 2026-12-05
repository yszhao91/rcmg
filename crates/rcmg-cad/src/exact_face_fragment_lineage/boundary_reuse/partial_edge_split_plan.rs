//! 边界复用的无副作用 B-Rep 部分边切分计划。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_topo::{BRepEdge, BRepTopology, CurveGeometry, EdgeId, EdgeSplitPoint, VertexId};

use super::super::{CertifiedBoundaryReuse, FaceFragmentLineageError};
mod diagnostic;

pub(super) type Plans = Vec<(EdgeId, Vec<EdgeSplitPoint>)>;

/// 只为几何上显著的内部端点建立计划，完整子边复用返回空计划。
pub(super) fn collect(
    topology: &BRepTopology,
    records: &[CertifiedBoundaryReuse],
    tolerance: f32,
) -> Result<Plans, FaceFragmentLineageError> {
    let mut plans = Plans::new();
    for record in records {
        let edge = topology
            .edges
            .get(record.brep_edge.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        for parameter in [record.brep_subrange.0, record.brep_subrange.1] {
            let point = rcmg_topo::evaluate_curve(&edge.curve, parameter);
            if parameter_endpoint(edge, parameter, tolerance)?.is_some() {
                continue;
            }
            let plan = match plans.iter_mut().find(|plan| plan.0 == record.brep_edge) {
                Some(plan) => plan,
                None => {
                    plans.push((record.brep_edge, Vec::new()));
                    plans.last_mut().expect("刚插入的切边计划必须存在")
                }
            };
            if plan
                .1
                .iter()
                .all(|existing| (existing.point - point).length() > tolerance)
            {
                plan.1.push(EdgeSplitPoint { parameter, point });
            }
        }
    }
    Ok(plans)
}

/// 切边计划与端点传播共享同一空间资格；参数不是长度，不能另造ULP阈值。
/// 只认证实际存储曲线求值点，不证明曲线误差或放宽后续graph→vertex预算。
/// Some为可复用端点；None为必须切开的严格内部；域外/不确证显式拒绝。
pub(super) fn parameter_endpoint(
    edge: &BRepEdge,
    parameter: f32,
    tolerance: f32,
) -> Result<Option<VertexId>, FaceFragmentLineageError> {
    let (a, b) = edge.parameter_range;
    if !parameter.is_finite() || !a.is_finite() || !b.is_finite() || a == b {
        return Err(diagnostic::invalid(
            edge,
            parameter,
            tolerance,
            "invalid-native-range",
            None,
        ));
    }
    let point = rcmg_topo::evaluate_curve(&edge.curve, parameter);
    let relation = |at| {
        classify_point_distance_f32(point, rcmg_topo::evaluate_curve(&edge.curve, at), tolerance)
            .map_err(|_| FaceFragmentLineageError::InvalidInput)
    };
    let start = relation(a)?;
    let end = relation(b)?;
    let within = PointDistanceRelation::Within;
    // 精确原生端点具有拓扑身份；短边两端均近时仍不能改绑它。
    if parameter == a && start == within {
        return Ok(Some(edge.start_vertex));
    }
    if parameter == b && end == within {
        return Ok(Some(edge.end_vertex));
    }
    // 非精确参数须先排除任一端未知，才能证明唯一端点；不能把未知当Outside。
    if start == PointDistanceRelation::Uncertain || end == PointDistanceRelation::Uncertain {
        return Err(diagnostic::invalid(
            edge,
            parameter,
            tolerance,
            "uncertain-point-distance",
            Some([start, end]),
        ));
    }
    let affine = matches!(&edge.curve, CurveGeometry::Line { .. });
    // 非仿射曲线保原16ULP参数近端合同，空间回到同坐标不证明到达拓扑端点。
    let scale = parameter.abs().max(a.abs()).max(b.abs()).max(1.);
    let slack = f64::from(f32::EPSILON * scale * 16.);
    let near = |at: f32| (f64::from(parameter) - f64::from(at)).abs() <= slack;
    let first = start == within && (affine || near(a));
    let last = end == within && (affine || near(b));
    if first && last && edge.start_vertex != edge.end_vertex {
        return Err(diagnostic::invalid(
            edge,
            parameter,
            tolerance,
            "both-distinct-endpoints",
            Some([start, end]),
        ));
    }
    if first || last {
        return Ok(Some(if first {
            edge.start_vertex
        } else {
            edge.end_vertex
        }));
    }
    if start == within || end == within {
        return Err(diagnostic::invalid(
            edge,
            parameter,
            tolerance,
            "spatially-near-nonnative-parameter",
            Some([start, end]),
        ));
    }
    if parameter <= a.min(b) || parameter >= a.max(b) {
        return Err(diagnostic::invalid(
            edge,
            parameter,
            tolerance,
            "outside-native-range",
            Some([start, end]),
        ));
    }
    Ok(None)
}

#[cfg(test)]
#[path = "partial_edge_split_plan/endpoint_contract_tests.rs"]
mod endpoint_contract_tests;
