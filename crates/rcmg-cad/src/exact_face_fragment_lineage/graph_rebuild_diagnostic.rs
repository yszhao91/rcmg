//! 交线图切分重建失败的稳定结构化诊断。

extern crate alloc;

use alloc::string::String;

use crate::{
    ExactIntersectionCurve3, ExactIntersectionEdge, IntersectionEdgeId, IntersectionGraphError,
    IntersectionParentEdgeId, IntersectionStrandId,
};

/// 交线图重建失败的具体规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphRebuildFailureRule {
    /// 子区间包含非有限参数。
    NonFiniteRange,
    /// 子区间两个参数完全相同。
    ZeroParameterSpan,
    /// 子边缺少稳定来源名称。
    EmptySourceName,
    /// 子区间超出非周期曲线的原生参数域。
    OutsideCurveNativeDomain,
    /// 图插入拒绝，但不属于上述前置规则。
    GraphInsertion,
    /// 最终图验证拒绝。
    FinalGraphValidation,
}

/// 图切分子边无法满足图协议时的可重放上下文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphRebuildDiagnostics {
    /// 切分前的来源图边。
    pub source_edge: IntersectionEdgeId,
    /// 待插入子边的参数区间位模式。
    pub graph_range_bits: [u32; 2],
    /// 曲线原生参数域；直线为 `None`，周期曲线报告一个基本周期。
    pub curve_native_domain_bits: Option<[u32; 2]>,
    /// 子区间是否保持反向参数方向。
    pub reversed: bool,
    /// 稳定来源名称。
    pub source_name: String,
    /// 连续交线身份。
    pub strand_id: IntersectionStrandId,
    /// arrangement 前的父边身份。
    pub parent_edge: IntersectionParentEdgeId,
    /// 失败规则。
    pub rule: GraphRebuildFailureRule,
    /// 底层图错误。
    pub graph_error: IntersectionGraphError,
}

impl GraphRebuildDiagnostics {
    pub(crate) fn insertion(
        edge: &ExactIntersectionEdge,
        range: (f32, f32),
        graph_error: IntersectionGraphError,
    ) -> Self {
        let native = curve_native_domain(&edge.curve);
        let rule = if !range.0.is_finite() || !range.1.is_finite() {
            GraphRebuildFailureRule::NonFiniteRange
        } else if range.0 == range.1 {
            GraphRebuildFailureRule::ZeroParameterSpan
        } else if edge.source_name.trim().is_empty() {
            GraphRebuildFailureRule::EmptySourceName
        } else if outside_non_periodic_native_domain(&edge.curve, range, native) {
            GraphRebuildFailureRule::OutsideCurveNativeDomain
        } else {
            GraphRebuildFailureRule::GraphInsertion
        };
        Self::new(edge, range, native, rule, graph_error)
    }

    pub(crate) fn final_validation(
        edge: &ExactIntersectionEdge,
        graph_error: IntersectionGraphError,
    ) -> Self {
        Self::new(
            edge,
            edge.parameter_range,
            curve_native_domain(&edge.curve),
            GraphRebuildFailureRule::FinalGraphValidation,
            graph_error,
        )
    }

    fn new(
        edge: &ExactIntersectionEdge,
        range: (f32, f32),
        native: Option<(f32, f32)>,
        rule: GraphRebuildFailureRule,
        graph_error: IntersectionGraphError,
    ) -> Self {
        Self {
            source_edge: edge.id,
            graph_range_bits: [range.0.to_bits(), range.1.to_bits()],
            curve_native_domain_bits: native.map(|domain| [domain.0.to_bits(), domain.1.to_bits()]),
            reversed: range.1 < range.0,
            source_name: edge.source_name.clone(),
            strand_id: edge.strand_id,
            parent_edge: edge.parent_edge,
            rule,
            graph_error,
        }
    }
}

fn curve_native_domain(curve: &ExactIntersectionCurve3) -> Option<(f32, f32)> {
    match curve {
        ExactIntersectionCurve3::Line(_) => None,
        ExactIntersectionCurve3::Circle(_) | ExactIntersectionCurve3::Ellipse(_) => {
            Some((0.0, core::f32::consts::TAU))
        }
        ExactIntersectionCurve3::Spline(spline) => Some(spline.parameter_range()),
    }
}

fn outside_non_periodic_native_domain(
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    native: Option<(f32, f32)>,
) -> bool {
    let ExactIntersectionCurve3::Spline(_) = curve else {
        return false;
    };
    let Some(native) = native else {
        return false;
    };
    let low = range.0.min(range.1);
    let high = range.0.max(range.1);
    low < native.0.min(native.1) || high > native.0.max(native.1)
}
