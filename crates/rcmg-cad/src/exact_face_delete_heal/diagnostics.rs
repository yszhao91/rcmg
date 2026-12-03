//! 删除面 healing 的无副作用预检诊断。

use alloc::vec::Vec;

use super::analysis::{
    ExactDeleteFaceAnalysisError, ExactDeleteFacePatchAnalysis, analyze_delete_face_patch,
};
use super::provider::{
    ExactDeleteFaceHealCapabilities, ExactDeleteFaceHealRequest,
    ExactDeleteFaceProviderApplicability, built_in_providers,
};

/// 单个 Provider 对实际请求的预检结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDeleteFaceProviderDiagnostic {
    /// Provider 的静态能力。
    pub capabilities: ExactDeleteFaceHealCapabilities,
    /// Provider 对当前拓扑和选择的适用性。
    pub applicability: ExactDeleteFaceProviderApplicability,
}

/// 一次删除面 healing 的共享分析和 Provider 预检结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDeleteFaceHealDiagnostic {
    /// 选中 patch 的权威拓扑分析。
    pub analysis: ExactDeleteFacePatchAnalysis,
    /// 按默认调度顺序排列的 Provider 预检。
    pub providers: Vec<ExactDeleteFaceProviderDiagnostic>,
}

/// 无副作用分析一个实际删除面请求。
pub fn diagnose_delete_face_healing(
    request: &ExactDeleteFaceHealRequest<'_>,
) -> Result<ExactDeleteFaceHealDiagnostic, ExactDeleteFaceAnalysisError> {
    let analysis =
        analyze_delete_face_patch(request.source, request.solid_index, request.deleted_faces)?;
    let providers = built_in_providers()
        .iter()
        .map(|provider| ExactDeleteFaceProviderDiagnostic {
            capabilities: provider.capabilities(),
            applicability: provider.assess(request, &analysis),
        })
        .collect();
    Ok(ExactDeleteFaceHealDiagnostic {
        analysis,
        providers,
    })
}
