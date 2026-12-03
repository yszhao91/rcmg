//! 叶子边界 p-curve 求交失败的稳定结构化诊断。

extern crate alloc;

use alloc::{string::String, vec::Vec};
use rcmg_topo::{EdgeId, FaceId, PCurveDomainError, PCurveError, ParametricCurve2D};

use crate::{IntersectionEdgeId, IntersectionParentEdgeId, IntersectionStrandId};

/// 参数曲线的结构种类，不依赖调试字符串判断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParametricCurve2DKind {
    /// 直线参数曲线。
    Line,
    /// 圆弧参数曲线。
    CircularArc,
    /// 椭圆弧参数曲线。
    EllipseArc,
    /// NURBS 参数曲线。
    Nurbs,
    /// 自适应折线参数曲线。
    AdaptivePolyline,
}

impl ParametricCurve2DKind {
    pub(crate) const fn of(curve: &ParametricCurve2D) -> Self {
        match curve {
            ParametricCurve2D::Line { .. } => Self::Line,
            ParametricCurve2D::CircularArc { .. } => Self::CircularArc,
            ParametricCurve2D::EllipseArc { .. } => Self::EllipseArc,
            ParametricCurve2D::Nurbs { .. } => Self::Nurbs,
            ParametricCurve2D::AdaptivePolyline { .. } => Self::AdaptivePolyline,
        }
    }
}

/// 返回有限参数曲线的权威原生定义域，不为解析无限曲线伪造边界。
pub(crate) fn pcurve_native_domain(curve: &ParametricCurve2D) -> Option<[u32; 2]> {
    match curve {
        ParametricCurve2D::Line { .. }
        | ParametricCurve2D::CircularArc { .. }
        | ParametricCurve2D::EllipseArc { .. } => None,
        ParametricCurve2D::Nurbs { degree, knots, .. } => {
            let end_index = knots.len().checked_sub(degree.checked_add(1)?)?;
            Some([
                knots.get(*degree)?.to_bits(),
                knots.get(end_index)?.to_bits(),
            ])
        }
        ParametricCurve2D::AdaptivePolyline { parameters, .. } => Some([
            parameters.first()?.to_bits(),
            parameters.last()?.to_bits(),
        ]),
    }
}

/// 求值失败发生在来源交线还是叶子边界曲线。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryIntersectionCurveSide {
    /// 待分割的交线参数曲线。
    Source,
    /// 叶子面的边界参数曲线。
    Boundary,
}

/// 求值失败发生的确定性算法阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryIntersectionStage {
    /// 尚未选定具体边界时，对来源 p-curve 的内部参数采样进行面域分类。
    DomainClassification,
    /// 初始参数采样。
    Sampling,
    /// 自适应区间细分。
    Subdivision,
    /// 二元牛顿精化。
    Newton,
    /// 数值导数估计。
    Derivative,
    /// 交点去重。
    Deduplication,
    /// 重合候选的仿射支撑识别。
    OverlapSupport,
    /// 重合区间端点搜索。
    OverlapSearch,
    /// 重合区间残差认证。
    OverlapCertificate,
}

/// 一条候选叶子边界的参数曲线身份与定义域。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryPCurveCandidateDiagnostics {
    /// 候选边界所属叶子面。
    pub leaf_face: FaceId,
    /// 候选 BRep 边。
    pub brep_edge: EdgeId,
    /// 参数曲线类型。
    pub kind: ParametricCurve2DKind,
    /// 此边出现位置使用的参数区间。
    pub range_bits: [u32; 2],
    /// 有界曲线的原生定义域；无限延伸的解析曲线为 `None`。
    pub native_domain_bits: Option<[u32; 2]>,
}

/// 来源 p-curve 在叶子面域分类前求值失败的可重放诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryDomainSamplingDiagnostics {
    /// 失败的权威交线图边。
    pub graph_edge: IntersectionEdgeId,
    /// arrangement 前的父边身份。
    pub parent_edge: IntersectionParentEdgeId,
    /// 连续交线 strand 身份。
    pub strand_id: IntersectionStrandId,
    /// 仅用于诊断的人类可读来源名。
    pub source_name: String,
    /// 来源 p-curve 类型。
    pub source_kind: ParametricCurve2DKind,
    /// 图边要求的参数区间。
    pub source_range_bits: [u32; 2],
    /// 来源 p-curve 的原生定义域。
    pub source_native_domain_bits: Option<[u32; 2]>,
    /// 尚未进入逐边界求交时可供路由的全部候选边界。
    pub boundary_candidates: Vec<BoundaryPCurveCandidateDiagnostics>,
    /// 周期 U；非周期面为零。
    pub period_bits: u32,
    /// 稳定失败阶段。
    pub stage: BoundaryIntersectionStage,
    /// 失败求值参数。
    pub parameter_bits: u32,
    /// 底层参数面域错误。
    pub error: PCurveDomainError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BoundaryCurveEvaluationFailure {
    pub side: BoundaryIntersectionCurveSide,
    pub stage: BoundaryIntersectionStage,
    pub parameter_bits: u32,
    pub seam_reference_bits: Option<u32>,
    pub error: PCurveError,
}

/// 参数曲线求交触发确定性预算的阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryIntersectionLimitKind {
    /// 来源交线的自适应采样达到样本预算。
    SourceSampling,
    /// 叶子边界的自适应采样达到样本预算。
    BoundarySampling,
    /// 候选段对达到精确求交预算。
    CandidatePairs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BoundaryCurveIntersectionLimit {
    pub first_samples: usize,
    pub second_samples: usize,
    pub candidate_pairs: usize,
    pub budget: usize,
    pub kind: BoundaryIntersectionLimitKind,
}

/// 一对待求交参数曲线的稳定上下文，由所有求交路径共享。
#[derive(Clone, Copy)]
pub(crate) struct BoundaryIntersectionContext<'a> {
    pub graph_edge: IntersectionEdgeId,
    pub boundary_edge: EdgeId,
    pub first: &'a ParametricCurve2D,
    pub first_range: (f32, f32),
    pub second: &'a ParametricCurve2D,
    pub second_range: (f32, f32),
    pub period: f32,
}

impl BoundaryIntersectionContext<'_> {
    /// 把底层求值失败投影为不依赖调试字符串的公开诊断。
    pub(crate) fn diagnostic(
        self,
        failure: BoundaryCurveEvaluationFailure,
    ) -> BoundaryIntersectionDiagnostics {
        let failed_curve = match failure.side {
            BoundaryIntersectionCurveSide::Source => self.first,
            BoundaryIntersectionCurveSide::Boundary => self.second,
        };
        BoundaryIntersectionDiagnostics {
            graph_edge: self.graph_edge,
            boundary_edge: self.boundary_edge,
            first_kind: ParametricCurve2DKind::of(self.first),
            second_kind: ParametricCurve2DKind::of(self.second),
            first_range_bits: [self.first_range.0.to_bits(), self.first_range.1.to_bits()],
            second_range_bits: [self.second_range.0.to_bits(), self.second_range.1.to_bits()],
            period_bits: self.period.to_bits(),
            side: failure.side,
            stage: failure.stage,
            parameter_bits: failure.parameter_bits,
            seam_reference_bits: failure.seam_reference_bits,
            error: PCurveDomainError::Curve {
                parameter_bits: failure.parameter_bits,
                native_range_bits: failed_curve
                    .native_parameter_range()
                    .map(|range| [range.0.to_bits(), range.1.to_bits()]),
                error: failure.error,
            },
        }
    }

    /// 把内部预算计数投影为稳定公开诊断。
    pub(crate) fn limit_diagnostic(
        self,
        limit: BoundaryCurveIntersectionLimit,
    ) -> BoundaryIntersectionLimitDiagnostics {
        BoundaryIntersectionLimitDiagnostics {
            graph_edge: self.graph_edge,
            boundary_edge: self.boundary_edge,
            first_kind: ParametricCurve2DKind::of(self.first),
            second_kind: ParametricCurve2DKind::of(self.second),
            first_samples: limit.first_samples,
            second_samples: limit.second_samples,
            candidate_pairs: limit.candidate_pairs,
            budget: limit.budget,
            kind: limit.kind,
        }
    }
}

/// 一对参数曲线求交失败时的完整可重放上下文。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundaryIntersectionDiagnostics {
    /// 被分割的权威交线图边。
    pub graph_edge: IntersectionEdgeId,
    /// 与交线相交的叶子边界拓扑边。
    pub boundary_edge: EdgeId,
    /// 交线参数曲线类型。
    pub first_kind: ParametricCurve2DKind,
    /// 叶子边界参数曲线类型。
    pub second_kind: ParametricCurve2DKind,
    /// 交线参数范围的 IEEE-754 位模式。
    pub first_range_bits: [u32; 2],
    /// 边界参数范围的 IEEE-754 位模式。
    pub second_range_bits: [u32; 2],
    /// 曲面 U 周期的 IEEE-754 位模式，零表示非周期。
    pub period_bits: u32,
    /// 发生错误的曲线侧。
    pub side: BoundaryIntersectionCurveSide,
    /// 发生错误的求交阶段。
    pub stage: BoundaryIntersectionStage,
    /// 触发错误的参数位模式。
    pub parameter_bits: u32,
    /// 周期对齐所用 seam 参考参数位模式。
    pub seam_reference_bits: Option<u32>,
    /// 底层参数曲线域错误。
    pub error: PCurveDomainError,
}

/// 参数曲线求交预算耗尽时的稳定结构化诊断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundaryIntersectionLimitDiagnostics {
    /// 被分割的权威交线图边。
    pub graph_edge: IntersectionEdgeId,
    /// 与交线相交的叶子边界拓扑边。
    pub boundary_edge: EdgeId,
    /// 来源交线参数曲线类型。
    pub first_kind: ParametricCurve2DKind,
    /// 叶子边界参数曲线类型。
    pub second_kind: ParametricCurve2DKind,
    /// 来源曲线最终样本数。
    pub first_samples: usize,
    /// 边界曲线最终样本数。
    pub second_samples: usize,
    /// 已检查的候选段对数。
    pub candidate_pairs: usize,
    /// 当前阶段的确定性预算。
    pub budget: usize,
    /// 预算耗尽阶段。
    pub kind: BoundaryIntersectionLimitKind,
}
