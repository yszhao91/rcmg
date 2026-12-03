//! 有限圆柱包络的严格识别。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use rcmg_topo::SurfaceGeometry;

use super::super::axis_geometry::{same_cylinder, unit};
use super::model::CylinderEnvelope;
use crate::exact_face_delete_heal::provider::ExactDeleteFaceHealRequest;

pub(super) fn recognize_envelope(
    request: &ExactDeleteFaceHealRequest<'_>,
) -> Result<CylinderEnvelope, &'static str> {
    if request.source.solids.len() != 1 {
        return Err("圆柱包络 healing 当前要求单实体");
    }
    let solid = request
        .source
        .solids
        .get(request.solid_index)
        .ok_or("目标实体不存在")?;
    if !solid.inner_shells.is_empty() {
        return Err("圆柱包络 healing 当前不支持内壳");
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
    let cylinder_faces = retained
        .iter()
        .filter_map(
            |face_id| match &request.source.faces.get(face_id.0)?.surface {
                SurfaceGeometry::Cylinder(cylinder) => Some((*face_id, *cylinder)),
                _ => None,
            },
        )
        .collect::<Vec<_>>();
    let Some((_, reference)) = cylinder_faces.first().copied() else {
        return Err("保留边界没有圆柱支撑面");
    };
    if !reference.radius.is_finite() || reference.radius <= request.options.tolerance {
        return Err("保留圆柱半径无效");
    }
    let axis = unit(reference.axis).ok_or("保留圆柱轴退化")?;
    if cylinder_faces
        .iter()
        .any(|(_, cylinder)| !same_cylinder(reference, *cylinder, request.options.tolerance))
    {
        return Err("保留边界包含多个不同圆柱支撑族");
    }

    let mut caps = Vec::new();
    for face_id in retained
        .iter()
        .filter(|face| !cylinder_faces.iter().any(|item| item.0 == **face))
    {
        let face = request.source.faces.get(face_id.0).ok_or("保留面不存在")?;
        let SurfaceGeometry::Plane(plane) = &face.surface else {
            return Err("保留边界除圆柱外包含非平面支撑面");
        };
        let normal = unit(plane.u_axis.cross(plane.v_axis)).ok_or("端面参数架退化")?;
        if normal.dot(axis).abs() < 1.0 - request.options.tolerance * 8.0 {
            return Err("保留平面不是圆柱轴向端面");
        }
        caps.push((*face_id, (plane.origin - reference.origin).dot(axis)));
    }
    if caps.len() < 2 {
        return Err("圆柱包络缺少两个轴向端面");
    }
    let minimum = caps
        .iter()
        .map(|item| item.1)
        .min_by(f32::total_cmp)
        .ok_or("圆柱最小端面不存在")?;
    let maximum = caps
        .iter()
        .map(|item| item.1)
        .max_by(f32::total_cmp)
        .ok_or("圆柱最大端面不存在")?;
    if maximum - minimum <= request.options.tolerance {
        return Err("圆柱轴向范围退化");
    }
    if caps.iter().any(|(_, value)| {
        (*value - minimum).abs() > request.options.tolerance * 8.0
            && (*value - maximum).abs() > request.options.tolerance * 8.0
    }) {
        return Err("保留边界包含中间轴向平面，不能唯一恢复圆柱包络");
    }
    Ok(CylinderEnvelope {
        cylinder: reference,
        axis,
        minimum,
        maximum,
        cylinder_sources: cylinder_faces.iter().map(|item| item.0).collect(),
        minimum_sources: caps
            .iter()
            .filter(|item| (item.1 - minimum).abs() <= request.options.tolerance * 8.0)
            .map(|item| item.0)
            .collect(),
        maximum_sources: caps
            .iter()
            .filter(|item| (item.1 - maximum).abs() <= request.options.tolerance * 8.0)
            .map(|item| item.0)
            .collect(),
    })
}
