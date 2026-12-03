//! 有限圆锥台包络的严格识别。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use rcmg_topo::SurfaceGeometry;

use super::super::axis_geometry::{same_cone, unit};
use super::model::ConeEnvelope;
use crate::exact_face_delete_heal::provider::ExactDeleteFaceHealRequest;

pub(super) fn recognize_envelope(
    request: &ExactDeleteFaceHealRequest<'_>,
) -> Result<ConeEnvelope, &'static str> {
    if request.source.solids.len() != 1 {
        return Err("圆锥台包络 healing 当前要求单实体");
    }
    let solid = request
        .source
        .solids
        .get(request.solid_index)
        .ok_or("目标实体不存在")?;
    if !solid.inner_shells.is_empty() {
        return Err("圆锥台包络 healing 当前不支持内壳");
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
    let cone_faces = retained
        .iter()
        .filter_map(
            |face_id| match &request.source.faces.get(face_id.0)?.surface {
                SurfaceGeometry::Cone(cone) => Some((*face_id, *cone)),
                _ => None,
            },
        )
        .collect::<Vec<_>>();
    let Some((_, reference)) = cone_faces.first().copied() else {
        return Err("保留边界没有圆锥支撑面");
    };
    if !reference.half_angle.is_finite()
        || reference.half_angle <= request.options.tolerance
        || reference.half_angle >= core::f32::consts::FRAC_PI_2 - request.options.tolerance
    {
        return Err("保留圆锥半角无效");
    }
    let axis = unit(reference.axis).ok_or("保留圆锥轴退化")?;
    if cone_faces
        .iter()
        .any(|(_, cone)| !same_cone(reference, *cone, request.options.tolerance))
    {
        return Err("保留边界包含多个不同圆锥支撑族");
    }

    let mut caps = Vec::new();
    for face_id in retained
        .iter()
        .filter(|face| !cone_faces.iter().any(|item| item.0 == **face))
    {
        let face = request.source.faces.get(face_id.0).ok_or("保留面不存在")?;
        let SurfaceGeometry::Plane(plane) = &face.surface else {
            return Err("保留边界除圆锥外包含非平面支撑面");
        };
        let normal = unit(plane.u_axis.cross(plane.v_axis)).ok_or("端面参数架退化")?;
        if normal.dot(axis).abs() < 1.0 - request.options.tolerance * 8.0 {
            return Err("保留平面不是圆锥轴向端面");
        }
        let axial = (plane.origin - reference.apex).dot(axis);
        if axial < -request.options.tolerance {
            return Err("端面位于圆锥反向锥瓣");
        }
        caps.push((*face_id, axial.max(0.0)));
    }
    if caps.is_empty() || caps.len() > 2 {
        return Err("圆锥包络必须包含一个顶点端面或两个圆锥台端面族");
    }
    let (minimum, maximum) = if caps.len() == 1 {
        (0.0, caps[0].1)
    } else {
        let minimum = caps
            .iter()
            .map(|item| item.1)
            .min_by(f32::total_cmp)
            .ok_or("圆锥最小端面不存在")?;
        let maximum = caps
            .iter()
            .map(|item| item.1)
            .max_by(f32::total_cmp)
            .ok_or("圆锥最大端面不存在")?;
        (minimum, maximum)
    };
    if maximum - minimum <= request.options.tolerance {
        return Err("圆锥轴向范围退化");
    }
    Ok(ConeEnvelope {
        cone: reference,
        axis,
        minimum,
        maximum,
        cone_sources: cone_faces.iter().map(|item| item.0).collect(),
        minimum_sources: caps
            .iter()
            .filter(|item| {
                minimum > request.options.tolerance
                    && (item.1 - minimum).abs() <= request.options.tolerance * 8.0
            })
            .map(|item| item.0)
            .collect(),
        maximum_sources: caps
            .iter()
            .filter(|item| (item.1 - maximum).abs() <= request.options.tolerance * 8.0)
            .map(|item| item.0)
            .collect(),
    })
}
