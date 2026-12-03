//! 圆锥台包络 healing Provider 装配。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rcmg_topo::{FaceId, SurfaceGeometry};

use super::build::build_cone;
use super::model::ConeEnvelope;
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
pub(in crate::exact_face_delete_heal) struct ConicalEnvelopeHealProvider;

impl ExactDeleteFaceHealProvider for ConicalEnvelopeHealProvider {
    fn capabilities(&self) -> ExactDeleteFaceHealCapabilities {
        ExactDeleteFaceHealCapabilities {
            provider_id: "delete_face.conical_envelope",
            planar_surfaces: true,
            analytic_quadric_surfaces: true,
            nurbs_surfaces: false,
            nested_shells: false,
            certified_material_proof: true,
            limitations: &[
                "保留边界必须是一个圆锥支撑族和合法轴向端面族",
                "不支持反向锥瓣、偏心端面或多圆锥组合体",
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
            ExactDeleteFaceHealError::ConicalEnvelopeRebuild(reason.to_string())
        })?;
        let candidate = build_cone(request.source_name, &envelope, request.options.tolerance)?;
        prove_local_symmetric_difference(
            request.source,
            request.solid_index,
            &candidate,
            &analysis.selected_components,
            request.options.tolerance,
        )?;
        let face_sources = candidate
            .faces
            .iter()
            .map(|face| candidate_face_sources(request, &envelope, &face.surface))
            .collect::<Vec<_>>();
        if face_sources.iter().any(Vec::is_empty) {
            return Err(ExactDeleteFaceHealError::ConicalEnvelopeRebuild(
                "结果面无法映射到保留圆锥或端面来源".to_string(),
            ));
        }
        Ok(ExactDeleteFaceHealResult {
            topology: candidate,
            face_sources,
            deleted_faces: request.deleted_faces.to_vec(),
        })
    }
}

fn candidate_face_sources(
    request: &ExactDeleteFaceHealRequest<'_>,
    envelope: &ConeEnvelope,
    surface: &SurfaceGeometry,
) -> Vec<String> {
    match surface {
        SurfaceGeometry::Cone(_) => source_names(request.source_name, &envelope.cone_sources),
        SurfaceGeometry::Plane(plane) => {
            let axial = (plane.origin - envelope.cone.apex).dot(envelope.axis);
            if envelope.minimum > request.options.tolerance
                && (axial - envelope.minimum).abs() <= request.options.tolerance * 8.0
            {
                source_names(request.source_name, &envelope.minimum_sources)
            } else if (axial - envelope.maximum).abs() <= request.options.tolerance * 8.0 {
                source_names(request.source_name, &envelope.maximum_sources)
            } else {
                Vec::new()
            }
        }
        _ => Vec::new(),
    }
}

fn source_names(prefix: &str, faces: &[FaceId]) -> Vec<String> {
    faces
        .iter()
        .map(|face| format!("{prefix}/face/{}", face.0))
        .collect()
}
