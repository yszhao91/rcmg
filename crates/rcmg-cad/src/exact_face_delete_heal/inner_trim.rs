//! 与保留面内裁剪环严格对应的孔洞 patch 填充 Provider。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use rcmg_topo::{EdgeId, FaceId};

use crate::exact_brep_sewing::{
    BRepSewingElement, ExactBRepSewingInput, ExactBRepSewingOptions, sew_brep_faces,
};
use crate::exact_surface_selective_untrim::{
    ExactSurfaceInnerTrimSelection, remove_selected_inner_trims,
};
use crate::exact_surface_untrim::ExactSurfaceUntrimElement;
use crate::{ExactShellClassifierOptions, assemble_nested_shells, classify_shell_containment};

use super::analysis::ExactDeleteFacePatchAnalysis;
use super::provider::{
    ExactDeleteFaceHealCapabilities, ExactDeleteFaceHealProvider, ExactDeleteFaceHealRequest,
    ExactDeleteFaceProviderApplicability,
};
use super::{ExactDeleteFaceHealError, ExactDeleteFaceHealResult};

#[derive(Debug, Clone, Copy)]
pub(super) struct InnerTrimFillProvider;

impl ExactDeleteFaceHealProvider for InnerTrimFillProvider {
    fn capabilities(&self) -> ExactDeleteFaceHealCapabilities {
        ExactDeleteFaceHealCapabilities {
            provider_id: "delete_face.inner_trim_fill",
            planar_surfaces: true,
            analytic_quadric_surfaces: true,
            nurbs_surfaces: true,
            nested_shells: true,
            certified_material_proof: true,
            limitations: &[
                "patch 边界必须与保留面的内裁剪环精确对应",
                "NURBS 或程序曲面仅支持无内壳实体",
                "嵌套壳重建仍要求解析壳分类器支持全部边界面",
            ],
        }
    }

    fn assess(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> ExactDeleteFaceProviderApplicability {
        match matching_fill_faces(request, analysis) {
            Ok(_) => ExactDeleteFaceProviderApplicability::Applicable,
            Err(reason) => ExactDeleteFaceProviderApplicability::Unsupported(reason),
        }
    }

    fn heal(
        &self,
        request: &ExactDeleteFaceHealRequest<'_>,
        analysis: &ExactDeleteFacePatchAnalysis,
    ) -> Result<ExactDeleteFaceHealResult, ExactDeleteFaceHealError> {
        let fill_selections = matching_fill_faces(request, analysis)
            .map_err(|_| ExactDeleteFaceHealError::InnerTrimBoundaryMismatch)?;
        let fill_faces = fill_selections
            .iter()
            .map(|selection| selection.face)
            .collect::<Vec<_>>();
        let untrimmed =
            remove_selected_inner_trims(request.source_name, request.source, &fill_selections)
                .map_err(|error| ExactDeleteFaceHealError::InnerTrimRebuild(error.to_string()))?;
        let source_solid = request
            .source
            .solids
            .get(request.solid_index)
            .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
        let has_inner_shells = !source_solid.inner_shells.is_empty();
        let outer = request
            .source
            .shells
            .get(source_solid.outer_shell.0)
            .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
        let deleted = request
            .deleted_faces
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let filled = fill_faces.iter().copied().collect::<BTreeSet<_>>();
        let mut retained = outer
            .faces
            .iter()
            .copied()
            .filter(|face| !deleted.contains(face) && !filled.contains(face))
            .collect::<Vec<_>>();
        for shell_id in &source_solid.inner_shells {
            let shell = request
                .source
                .shells
                .get(shell_id.0)
                .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
            retained.extend(shell.faces.iter().copied());
        }

        let untrim_name = format!("{}/__inner_trim_fill", request.source_name);
        let sewn = sew_brep_faces(
            &[
                ExactBRepSewingInput {
                    source_name: request.source_name,
                    topology: request.source,
                    faces: retained,
                },
                ExactBRepSewingInput {
                    source_name: &untrim_name,
                    topology: &untrimmed.topology,
                    faces: untrimmed
                        .topology
                        .faces
                        .iter()
                        .map(|face| face.id)
                        .collect(),
                },
            ],
            ExactBRepSewingOptions {
                tolerance: request.options.tolerance,
                require_closed: true,
                create_solids: !has_inner_shells,
            },
        )
        .map_err(|error| ExactDeleteFaceHealError::InnerTrimRebuild(error.to_string()))?;
        if sewn.shells.iter().any(|shell| !shell.closed) {
            return Err(ExactDeleteFaceHealError::InnerTrimRebuild(
                "缝合结果包含开放壳".to_string(),
            ));
        }
        let mut topology = sewn.topology;
        if has_inner_shells {
            let shell_ids = sewn
                .shells
                .iter()
                .map(|shell| shell.shell)
                .collect::<Vec<_>>();
            let containments = classify_shell_containment(
                &topology,
                &shell_ids,
                ExactShellClassifierOptions::default(),
            )
            .map_err(|error| ExactDeleteFaceHealError::InnerTrimRebuild(error.to_string()))?;
            assemble_nested_shells(&mut topology, &shell_ids, &containments)
                .map_err(|error| ExactDeleteFaceHealError::InnerTrimRebuild(error.to_string()))?;
        }
        if topology.solids.len() != 1 {
            return Err(ExactDeleteFaceHealError::InnerTrimRebuild(
                "重建结果没有保持单实体".to_string(),
            ));
        }

        let untrim_sources = untrimmed
            .provenance
            .iter()
            .filter_map(|item| {
                if let ExactSurfaceUntrimElement::Face(face) = item.element {
                    Some((face.0, item.source_name.clone()))
                } else {
                    None
                }
            })
            .collect::<BTreeMap<_, _>>();
        let mut face_sources = alloc::vec![Vec::new(); topology.faces.len()];
        for provenance in sewn.provenance {
            let BRepSewingElement::Face(face) = provenance.element else {
                continue;
            };
            let source = if provenance.source_name.starts_with(&untrim_name) {
                parse_face_suffix(&provenance.source_name)
                    .and_then(|id| untrim_sources.get(&id))
                    .cloned()
            } else {
                Some(provenance.source_name)
            };
            if let Some(source) = source
                && face.0 < face_sources.len()
            {
                face_sources[face.0].push(source);
            }
        }
        if face_sources.iter().any(Vec::is_empty) {
            return Err(ExactDeleteFaceHealError::InnerTrimRebuild(
                "结果面缺少稳定来源".to_string(),
            ));
        }
        Ok(ExactDeleteFaceHealResult {
            topology,
            face_sources,
            deleted_faces: deleted.into_iter().collect(),
        })
    }
}

fn matching_fill_faces(
    request: &ExactDeleteFaceHealRequest<'_>,
    analysis: &ExactDeleteFacePatchAnalysis,
) -> Result<Vec<ExactSurfaceInnerTrimSelection>, &'static str> {
    if request.source.solids.len() != 1 {
        return Err("内裁剪填充当前要求单实体输入");
    }
    let mut patch_loops = BTreeMap::<FaceId, Vec<BTreeSet<EdgeId>>>::new();
    for boundary in &analysis.boundary_loops {
        if boundary.retained_faces.len() != 1 {
            return Err("patch 边界环邻接多个保留面");
        }
        patch_loops
            .entry(boundary.retained_faces[0])
            .or_default()
            .push(boundary.edges.iter().copied().collect());
    }
    if patch_loops.is_empty() {
        return Err("patch 没有闭合边界环");
    }
    let mut selections = Vec::new();
    for (face_id, expected) in &patch_loops {
        let face = request.source.faces.get(face_id.0).ok_or("保留面不存在")?;
        let actual = face
            .inner_loops
            .iter()
            .map(|loop_id| {
                request
                    .source
                    .loops
                    .get(loop_id.0)
                    .map(|boundary| {
                        (
                            *loop_id,
                            boundary.edges.iter().map(|edge| edge.edge_id).collect(),
                        )
                    })
                    .ok_or("保留面的内裁剪环不存在")
            })
            .collect::<Result<Vec<(rcmg_topo::LoopId, BTreeSet<EdgeId>)>, _>>()?;
        let mut matched = BTreeSet::new();
        for edges in expected {
            let Some((loop_id, _)) = actual
                .iter()
                .find(|(loop_id, actual)| !matched.contains(loop_id) && actual == edges)
            else {
                return Err("patch 边界与保留面的内裁剪环不一致");
            };
            matched.insert(*loop_id);
        }
        selections.push(ExactSurfaceInnerTrimSelection {
            face: *face_id,
            removed_inner_loops: matched.into_iter().collect(),
        });
    }
    Ok(selections)
}

fn parse_face_suffix(source_name: &str) -> Option<usize> {
    source_name.rsplit_once("/face/")?.1.parse().ok()
}
