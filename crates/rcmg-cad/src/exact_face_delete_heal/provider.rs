//! 删除面 healing 的可插拔 Provider 调度。

use alloc::vec::Vec;

use rcmg_topo::{BRepTopology, FaceId};

use super::conical_envelope::ConicalEnvelopeHealProvider;
use super::cylindrical_envelope::CylindricalEnvelopeHealProvider;
use super::inner_trim::InnerTrimFillProvider;
use super::material_proof::prove_local_symmetric_difference;
use super::spherical_envelope::SphericalEnvelopeHealProvider;
use super::toroidal_envelope::ToroidalEnvelopeHealProvider;
use super::{
    ExactDeleteFaceAnalysisError, ExactDeleteFaceHealError, ExactDeleteFaceHealOptions,
    ExactDeleteFaceHealResult, ExactDeleteFacePatchAnalysis, ExactDeleteFaceSupportKind,
    analyze_delete_face_patch, heal_deleted_planar_faces,
};

/// 一次删除面 healing 请求。
#[derive(Debug, Clone, Copy)]
pub struct ExactDeleteFaceHealRequest<'a> {
    /// 稳定来源名。
    pub source_name: &'a str,
    /// 权威源 B-Rep。
    pub source: &'a BRepTopology,
    /// 目标实体索引。
    pub solid_index: usize,
    /// 要消费的稳定面 ID。
    pub deleted_faces: &'a [FaceId],
    /// 容差与资源选项。
    pub options: ExactDeleteFaceHealOptions,
}

/// Provider 的真实能力声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactDeleteFaceHealCapabilities {
    /// 稳定 Provider 标识。
    pub provider_id: &'static str,
    /// 是否支持平面支撑面延伸和重建。
    pub planar_surfaces: bool,
    /// 是否支持圆柱、圆锥、球面和环面延伸。
    pub analytic_quadric_surfaces: bool,
    /// 是否支持 NURBS 和一般程序曲面。
    pub nurbs_surfaces: bool,
    /// 是否支持一个实体同时包含外壳和内壳。
    pub nested_shells: bool,
    /// 是否对结果执行严格材料域证明。
    pub certified_material_proof: bool,
    /// 不能由布尔字段完整表达的条件能力边界。
    pub limitations: &'static [&'static str],
}

/// Provider 对请求的静态适用性判断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactDeleteFaceProviderApplicability {
    /// Provider 能够尝试执行该请求。
    Applicable,
    /// Provider 能力域不覆盖该请求。
    Unsupported(&'static str),
}

/// 一个独立、可替换的删除面 healing Provider。
pub trait ExactDeleteFaceHealProvider {
    /// 返回可查询能力，不以类型名推断能力。
    fn capabilities(&self) -> ExactDeleteFaceHealCapabilities;

    /// 在不修改输入的前提下判断请求是否属于能力域。
    fn assess(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> ExactDeleteFaceProviderApplicability;

    /// 事务式执行 healing，失败时不得修改源拓扑。
    fn heal(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> Result<ExactDeleteFaceHealResult, ExactDeleteFaceHealError>;
}

/// 单个 Provider 的调度结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDeleteFaceProviderAttempt {
    /// Provider 稳定标识。
    pub provider_id: &'static str,
    /// 不适用原因或内核失败原因。
    pub outcome: ExactDeleteFaceProviderOutcome,
}

/// Provider 调度结果分类。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactDeleteFaceProviderOutcome {
    /// 能力域不覆盖请求。
    Unsupported(&'static str),
    /// Provider 接受请求，但几何或证明阶段失败。
    Failed(ExactDeleteFaceHealError),
}

/// 所有 Provider 都无法完成请求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactDeleteFaceDispatchError {
    /// 共享 patch 分析失败，任何 Provider 都不应运行。
    Analysis(ExactDeleteFaceAnalysisError),
    /// 全部 Provider 都不适用或执行失败。
    Providers {
        /// 按调度顺序保留的全部尝试记录。
        attempts: Vec<ExactDeleteFaceProviderAttempt>,
    },
}

impl core::fmt::Display for ExactDeleteFaceDispatchError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self::Providers { attempts } = self else {
            let Self::Analysis(error) = self else {
                unreachable!()
            };
            return write!(formatter, "删除面 healing 前置分析失败: {error}");
        };
        formatter.write_str("没有删除面 healing Provider 完成请求")?;
        for attempt in attempts {
            match &attempt.outcome {
                ExactDeleteFaceProviderOutcome::Unsupported(reason) => {
                    write!(formatter, "; {} 不适用: {reason}", attempt.provider_id)?;
                }
                ExactDeleteFaceProviderOutcome::Failed(error) => {
                    write!(formatter, "; {} 失败: {error}", attempt.provider_id)?;
                }
            }
        }
        Ok(())
    }
}

/// 使用调用方提供的有序 Provider 集合执行 healing。
pub fn heal_deleted_faces_with_providers(
    request: &ExactDeleteFaceHealRequest<'_>,
    providers: &[&dyn ExactDeleteFaceHealProvider],
) -> Result<ExactDeleteFaceHealResult, ExactDeleteFaceDispatchError> {
    let analysis =
        analyze_delete_face_patch(request.source, request.solid_index, request.deleted_faces)
            .map_err(ExactDeleteFaceDispatchError::Analysis)?;
    let mut attempts = Vec::new();
    for provider in providers {
        let capabilities = provider.capabilities();
        match provider.assess(request, &analysis) {
            ExactDeleteFaceProviderApplicability::Unsupported(reason) => {
                attempts.push(ExactDeleteFaceProviderAttempt {
                    provider_id: capabilities.provider_id,
                    outcome: ExactDeleteFaceProviderOutcome::Unsupported(reason),
                });
            }
            ExactDeleteFaceProviderApplicability::Applicable => {
                match provider.heal(request, &analysis) {
                    Ok(result) => return Ok(result),
                    Err(error) => attempts.push(ExactDeleteFaceProviderAttempt {
                        provider_id: capabilities.provider_id,
                        outcome: ExactDeleteFaceProviderOutcome::Failed(error),
                    }),
                }
            }
        }
    }
    Err(ExactDeleteFaceDispatchError::Providers { attempts })
}

/// 使用 RCMG 内建 Provider 栈执行删除面 healing。
pub fn heal_deleted_faces(
    request: &ExactDeleteFaceHealRequest<'_>,
) -> Result<ExactDeleteFaceHealResult, ExactDeleteFaceDispatchError> {
    heal_deleted_faces_with_providers(request, &built_in_providers())
}

/// 返回内建 healing Provider 的可查询能力，顺序与默认调度一致。
#[must_use]
pub fn delete_face_heal_provider_capabilities() -> Vec<ExactDeleteFaceHealCapabilities> {
    built_in_providers()
        .iter()
        .map(|provider| provider.capabilities())
        .collect()
}

static INNER_TRIM_PROVIDER: InnerTrimFillProvider = InnerTrimFillProvider;
static CYLINDRICAL_PROVIDER: CylindricalEnvelopeHealProvider = CylindricalEnvelopeHealProvider;
static CONICAL_PROVIDER: ConicalEnvelopeHealProvider = ConicalEnvelopeHealProvider;
static SPHERICAL_PROVIDER: SphericalEnvelopeHealProvider = SphericalEnvelopeHealProvider;
static TOROIDAL_PROVIDER: ToroidalEnvelopeHealProvider = ToroidalEnvelopeHealProvider;
static PLANAR_PROVIDER: PlanarHalfspaceHealProvider = PlanarHalfspaceHealProvider;

pub(super) fn built_in_providers() -> [&'static dyn ExactDeleteFaceHealProvider; 6] {
    [
        &INNER_TRIM_PROVIDER,
        &CYLINDRICAL_PROVIDER,
        &CONICAL_PROVIDER,
        &SPHERICAL_PROVIDER,
        &TOROIDAL_PROVIDER,
        &PLANAR_PROVIDER,
    ]
}

#[derive(Debug, Clone, Copy)]
struct PlanarHalfspaceHealProvider;

impl ExactDeleteFaceHealProvider for PlanarHalfspaceHealProvider {
    fn capabilities(&self) -> ExactDeleteFaceHealCapabilities {
        ExactDeleteFaceHealCapabilities {
            provider_id: "delete_face.planar_support_extension",
            planar_surfaces: true,
            analytic_quadric_surfaces: true,
            nurbs_surfaces: false,
            nested_shells: false,
            certified_material_proof: true,
            limitations: &[
                "保留外壳面必须全部为解析平面",
                "删除 patch 不支持一般 NURBS 或程序曲面",
            ],
        }
    }

    fn assess(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> ExactDeleteFaceProviderApplicability {
        let Some(solid) = request.source.solids.get(request.solid_index) else {
            return ExactDeleteFaceProviderApplicability::Unsupported("目标实体不存在");
        };
        if !solid.inner_shells.is_empty() {
            return ExactDeleteFaceProviderApplicability::Unsupported("目标实体包含内壳");
        }
        if analysis
            .retained_support_kinds
            .iter()
            .any(|kind| *kind != ExactDeleteFaceSupportKind::Plane)
            || analysis
                .selected_support_kinds
                .contains(&ExactDeleteFaceSupportKind::General)
        {
            return ExactDeleteFaceProviderApplicability::Unsupported(
                "保留边界包含非平面支撑面，或删除 patch 包含一般曲面",
            );
        }
        ExactDeleteFaceProviderApplicability::Applicable
    }

    fn heal(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> Result<ExactDeleteFaceHealResult, ExactDeleteFaceHealError> {
        let healed = heal_deleted_planar_faces(
            request.source_name,
            request.source,
            request.solid_index,
            request.deleted_faces,
            request.options,
        )?;
        prove_local_symmetric_difference(
            request.source,
            request.solid_index,
            &healed.topology,
            &analysis.selected_components,
            request.options.tolerance,
        )?;
        Ok(healed)
    }
}
