//! 平面排列的结构化诊断。

use alloc::{string::String, vec::Vec};

/// 平面排列诊断代码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarDiagnosticCode {
    /// 曲线区间退化为零长度边。
    ZeroLengthEdge,
    /// 两条来源曲线生成同一拓扑边。
    CoincidentEdge,
    /// 两条参数曲线存在连续重合区间。
    CurveOverlap,
    /// 单条曲线存在自交。
    SelfIntersection,
    /// 完整区间未获退化证书，或其几何无法进行有限数验证。
    UncertifiedInterval,
    /// 连通分量包含开放端点。
    OpenComponent,
}

/// 诊断严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarDiagnosticSeverity {
    /// 不阻止区域提取，但需要操作者关注。
    Warning,
    /// 输入不能形成无歧义平面排列。
    Error,
}

/// 关联稳定来源 ID 和二维位置的诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarDiagnostic<I> {
    /// 稳定诊断代码。
    pub code: PlanarDiagnosticCode,
    /// 严重级别。
    pub severity: PlanarDiagnosticSeverity,
    /// 人类可读说明。
    pub message: String,
    /// 关联的来源对象。
    pub source_ids: Vec<I>,
    /// 可选诊断位置。
    pub point: Option<[f32; 2]>,
}

impl<I> PlanarDiagnostic<I> {
    pub(super) fn error(
        code: PlanarDiagnosticCode,
        message: impl Into<String>,
        source_ids: Vec<I>,
        point: Option<[f32; 2]>,
    ) -> Self {
        Self {
            code,
            severity: PlanarDiagnosticSeverity::Error,
            message: message.into(),
            source_ids,
            point,
        }
    }

    pub(super) fn warning(
        code: PlanarDiagnosticCode,
        message: impl Into<String>,
        source_ids: Vec<I>,
        point: Option<[f32; 2]>,
    ) -> Self {
        Self {
            code,
            severity: PlanarDiagnosticSeverity::Warning,
            message: message.into(),
            source_ids,
            point,
        }
    }
}
