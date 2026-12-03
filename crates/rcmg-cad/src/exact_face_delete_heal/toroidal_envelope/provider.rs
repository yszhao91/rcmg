//! 环面包络 healing Provider 装配。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::build::build_torus;
use super::recognition::recognize_envelope;
use crate::exact_face_delete_heal::analysis::{
    ExactDeleteFacePatchAnalysis, ExactDeleteFaceSupportKind,
};
use crate::exact_face_delete_heal::material_proof::prove_local_symmetric_difference;
use crate::exact_face_delete_heal::provider::{
    ExactDeleteFaceHealCapabilities, ExactDeleteFaceHealProvider, ExactDeleteFaceHealRequest,
    ExactDeleteFaceProviderApplicability,
};
use crate::exact_face_delete_heal::{ExactDeleteFaceHealError, ExactDeleteFaceHealResult};

#[derive(Debug, Clone, Copy)]
pub(in crate::exact_face_delete_heal) struct ToroidalEnvelopeHealProvider;

impl ExactDeleteFaceHealProvider for ToroidalEnvelopeHealProvider {
    fn capabilities(&self) -> ExactDeleteFaceHealCapabilities {
        ExactDeleteFaceHealCapabilities {
            provider_id: "delete_face.toroidal_envelope",
            planar_surfaces: false,
            analytic_quadric_surfaces: true,
            nurbs_surfaces: false,
            nested_shells: false,
            certified_material_proof: true,
            limitations: &[
                "保留边界必须全部属于唯一完整环面支撑族",
                "仅支持非自交环形环面",
            ],
        }
    }

    fn assess(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> ExactDeleteFaceProviderApplicability {
        if analysis
            .selected_support_kinds
            .contains(&ExactDeleteFaceSupportKind::General)
        {
            return ExactDeleteFaceProviderApplicability::Unsupported("删除 patch 包含一般曲面");
        }
        match recognize_envelope(request) {
            Ok(_) => ExactDeleteFaceProviderApplicability::Applicable,
            Err(reason) => ExactDeleteFaceProviderApplicability::Unsupported(reason),
        }
    }

    fn heal(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> Result<ExactDeleteFaceHealResult, ExactDeleteFaceHealError> {
        let envelope = recognize_envelope(request).map_err(|reason| {
            ExactDeleteFaceHealError::ToroidalEnvelopeRebuild(reason.to_string())
        })?;
        let candidate = build_torus(request.source_name, &envelope, request.options.tolerance)?;
        prove_local_symmetric_difference(
            request.source,
            request.solid_index,
            &candidate,
            &analysis.selected_components,
            request.options.tolerance,
        )?;
        if candidate
            .faces
            .iter()
            .any(|face| !matches!(&face.surface, rcmg_topo::SurfaceGeometry::Torus(_)))
        {
            return Err(ExactDeleteFaceHealError::ToroidalEnvelopeRebuild(
                "环体重建产生了非环面边界".to_string(),
            ));
        }
        let sources = envelope
            .sources
            .iter()
            .map(|face| format!("{}/face/{}", request.source_name, face.0))
            .collect::<Vec<String>>();
        Ok(ExactDeleteFaceHealResult {
            face_sources: alloc::vec![sources; candidate.faces.len()],
            topology: candidate,
            deleted_faces: request.deleted_faces.to_vec(),
        })
    }
}
