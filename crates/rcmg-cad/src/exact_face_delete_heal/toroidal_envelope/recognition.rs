//! 完整环面包络的严格识别。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use rcmg_topo::SurfaceGeometry;

use super::super::support_geometry::same_torus;
use super::model::TorusEnvelope;
use crate::exact_face_delete_heal::provider::ExactDeleteFaceHealRequest;

pub(super) fn recognize_envelope(
    request: &ExactDeleteFaceHealRequest<'_>,
) -> Result<TorusEnvelope, &'static str> {
    if request.source.solids.len() != 1 {
        return Err("环面包络 healing 当前要求单实体");
    }
    let solid = request
        .source
        .solids
        .get(request.solid_index)
        .ok_or("目标实体不存在")?;
    if !solid.inner_shells.is_empty() {
        return Err("环面包络 healing 当前不支持内壳");
    }
    let shell = request
        .source
        .shells
        .get(solid.outer_shell.0)
        .ok_or("目标外壳不存在")?;
    let deleted = request
        .deleted_faces
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let retained = shell
        .faces
        .iter()
        .copied()
        .filter(|face| !deleted.contains(face))
        .collect::<Vec<_>>();
    let torus_faces = retained
        .iter()
        .map(|face_id| {
            let face = request.source.faces.get(face_id.0).ok_or("保留面不存在")?;
            match &face.surface {
                SurfaceGeometry::Torus(torus) => Ok((*face_id, *torus)),
                _ => Err("保留边界包含非环面支撑面"),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let Some((_, reference)) = torus_faces.first().copied() else {
        return Err("保留边界没有环面支撑面");
    };
    if !reference.major_radius.is_finite()
        || !reference.minor_radius.is_finite()
        || reference.minor_radius <= request.options.tolerance
        || reference.major_radius <= reference.minor_radius + request.options.tolerance
    {
        return Err("仅支持非自交的环形环面包络");
    }
    if reference.axis.length() <= request.options.tolerance {
        return Err("保留环面轴退化");
    }
    if torus_faces
        .iter()
        .any(|(_, torus)| !same_torus(reference, *torus, request.options.tolerance))
    {
        return Err("保留边界包含多个不同环面支撑族");
    }
    Ok(TorusEnvelope {
        torus: reference,
        sources: torus_faces.into_iter().map(|item| item.0).collect(),
    })
}
