//! 单个开放面首次拉伸：复用原精确拉伸及解析平面规范化，不另写挤出算法。

use alloc::{collections::BTreeSet, string::String};
use rcmg_topo::{FaceId, FaceOrientation};
mod shared;

use super::{
    DirectBodySourceError as Error, canonical, evolution, index, profile, types::*, validate,
};

/// 把独立开放面的当前来源拉成闭合实体，返回新来源及确证演化。
/// 距离为实体局部长度；闭体后续推拉不由本首次拉伸入口假装支持。
pub fn extrude_open_face(
    source: &DirectBodySource,
    face_id: &str,
    distance: f32,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    super::surface_work::single(super::surface_work::apply(
        source,
        face_id,
        distance,
        allocator,
        super::surface_work::Operation::Extrude,
    )?)
}

pub(super) fn in_scope<P: rcmg_mesh::PolygonBoundaryPolicy>(
    source: &DirectBodySource,
    decoded: super::DecodedDirectBody,
    face_id: &str,
    distance: f32,
    allocator: &mut impl FnMut() -> String,
    retained_vertices: &[String],
) -> Result<DirectBodyEditResult, Error> {
    if !distance.is_finite() || distance.abs() <= source.tolerance {
        return Err(Error::InvalidDistance);
    }
    decoded.surface_edit_scope()?;
    let face_index = index::locate(&decoded.index, face_id, DirectBodyElementKind::Face)?;
    let topology = &decoded.topology;
    if !topology.solids.is_empty()
        || topology.faces.len() != 1
        || topology.shells.len() != 1
        || topology.shells[0].closed
        || topology.shells[0].faces != [FaceId(face_index)]
    {
        return Err(Error::NotSingleOpenFace);
    }
    let prepared = profile::from_face::<P>(source, topology, FaceId(face_index))?;
    let mut result = build::<P>(
        &prepared,
        topology.faces[face_index].orientation,
        distance,
        source.tolerance,
    )?;
    let preserved =
        shared::retained_base_slots(source, &decoded, &prepared, &mut result, retained_vertices)?;
    // v4沿原Face pcurve/Extrude谱系形成原生计划，在任何持久ID前认证；不降版后补表。
    let next = super::identity::encode(source, &result.topology, &preserved, allocator)?;
    let mut retained = preserved
        .values()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    // 不可选的原生/解析支撑可以按原记录完整复用，同名但改内容仍不获准。
    for old in source.plane_supports.iter().flatten() {
        if next.plane_supports.iter().flatten().any(|new| new == old) {
            retained.insert(old.id.as_str());
        }
    }
    for old in source.analytic_curves.iter().flatten() {
        if next.analytic_curves.iter().flatten().any(|new| new == old) {
            retained.insert(old.id.as_str());
        }
    }
    let previous_ids = index::all_ids(source).collect::<BTreeSet<_>>();
    if let Some(id) =
        index::all_ids(&next).find(|id| previous_ids.contains(id) && !retained.contains(id))
    {
        return Err(Error::InvalidStableId(id.into()));
    }
    let provenance = evolution::from_extrusion(source, &next, &result, &prepared.start_vertices);
    // 真正存续base不再被一对多演化误判为歧义；新top仍由同一identity Owner列generated。
    let evolution = shared::retained_evolution(source, &decoded, &next, &preserved, provenance)?;
    let primary_face = next.faces[result.regions[0].top_face.0].id.clone();
    Ok(DirectBodyEditResult {
        source: next,
        evolution,
        primary_face,
    })
}

/// 开放首拉与闭体推拉共用同一精确拉伸适配，不产生临时作者/稳定ID。
pub(super) fn build<P: rcmg_mesh::PolygonBoundaryPolicy>(
    prepared: &profile::PreparedFace,
    orientation: FaceOrientation,
    distance: f32,
    tolerance: f32,
) -> Result<crate::ExactExtrudeResult, Error> {
    let origin = validate::xyz(prepared.plane.origin);
    let u = validate::xyz(prepared.plane.u_axis);
    let v = validate::xyz(prepared.plane.v_axis);
    let sign = if orientation == FaceOrientation::Reversed {
        -1.0
    } else {
        1.0
    };
    let mut result = crate::exact_extrude::extrude_exact_regions_with_boundary::<P>(
        core::slice::from_ref(&prepared.region),
        origin,
        u,
        v,
        u.cross(v).normalize() * (distance * sign),
        tolerance,
    )
    .map_err(Error::Kernel)?;
    // 原挤出侧壁是CurveExtrusion(Line)。原识别器证明它为Plane后重建原p-curve，
    // 不能只改surface枚举却继续使用旧拉伸UV参数域。
    let analytic = prepared
        .region
        .outer
        .edges
        .iter()
        .chain(
            prepared
                .region
                .holes
                .iter()
                .flat_map(|ring| ring.edges.iter()),
        )
        .any(|edge| matches!(edge.curve, rcmg_topo::CurveGeometry::CircularArc { .. }));
    if analytic {
        // 原ExactExtrude已提供本次侧壁来源；圆弧参数u就是原native angle。
        // 把其parameter_line的乘除舍入恢复为确切恒等映射，不从采样猜测圆。
        for provenance in &result.edges {
            if matches!(
                &result.topology.faces[provenance.side_face.0].surface,
                rcmg_topo::SurfaceGeometry::CurveExtrusion {
                    profile: rcmg_topo::CurveGeometry::CircularArc { .. },
                    ..
                }
            ) {
                for p in result.topology.pcurves.iter_mut().filter(|p| {
                    p.face_id == provenance.side_face
                        && (p.edge_id == provenance.base_edge || p.edge_id == provenance.top_edge)
                }) {
                    let rcmg_topo::ParametricCurve2D::Line { origin, direction } = &mut p.curve
                    else {
                        return Err(Error::UnsupportedGeometry("原圆弧拉伸侧壁pcurve不是Line"));
                    };
                    origin[0] = 0.;
                    direction[0] = 1.;
                }
            }
        }
    }
    canonical::family_with_boundary::<P>(&mut result.topology, tolerance, analytic)?;
    Ok(result)
}
