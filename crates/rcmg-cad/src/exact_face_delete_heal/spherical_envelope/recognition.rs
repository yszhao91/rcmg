//! 完整球面包络的严格识别。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use rcmg_topo::SurfaceGeometry;

use super::super::support_geometry::same_sphere;
use super::model::SphereEnvelope;
use crate::exact_face_delete_heal::provider::ExactDeleteFaceHealRequest;

pub(super) fn recognize_envelope(
    request: &ExactDeleteFaceHealRequest<'_>,
) -> Result<SphereEnvelope, &'static str> {
    if request.source.solids.len() != 1 {
        return Err("球面包络 healing 当前要求单实体");
    }
    let solid = request
        .source
        .solids
        .get(request.solid_index)
        .ok_or("目标实体不存在")?;
    if !solid.inner_shells.is_empty() {
        return Err("球面包络 healing 当前不支持内壳");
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
    let sphere_faces = retained
        .iter()
        .map(|face_id| {
            let face = request.source.faces.get(face_id.0).ok_or("保留面不存在")?;
            match &face.surface {
                SurfaceGeometry::Sphere(sphere) => Ok((*face_id, *sphere)),
                _ => Err("保留边界包含非球面支撑面"),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let Some((_, reference)) = sphere_faces.first().copied() else {
        return Err("保留边界没有球面支撑面");
    };
    if !reference.radius.is_finite() || reference.radius <= request.options.tolerance {
        return Err("保留球面半径无效");
    }
    if sphere_faces
        .iter()
        .any(|(_, sphere)| !same_sphere(reference, *sphere, request.options.tolerance))
    {
        return Err("保留边界包含多个不同球面支撑族");
    }
    Ok(SphereEnvelope {
        sphere: reference,
        sources: sphere_faces.into_iter().map(|item| item.0).collect(),
    })
}
