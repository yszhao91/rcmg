//! 原Face点来源和真实Vertex的参数恢复共用同一核验；不把候选UV当身份/整段证书。
use super::*;
use alloc::collections::{BTreeMap, btree_map::Entry};
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_topo::{PCurveDomainOptions, ParameterFaceLocation, TessellatedParameterFace};

/// Some为已获原点/参数资格；None为原Owner已证Outside；未知始终返回Err。
pub(super) fn prepare(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    domains: &mut BTreeMap<FaceId, TessellatedParameterFace>,
    id: FaceId,
    point: XYZ<f32>,
    hint: Option<[f32; 2]>,
) -> Result<Option<[f32; 2]>, Error> {
    let face = &decoded.topology.faces[id.0];
    let uv = match hint {
        Some(uv) if uv.iter().all(|v| v.is_finite()) => uv,
        Some(_) => return Err(Error::UncertifiedJunction),
        None => {
            crate::ExactAnalyticSurface::project_geometry(&face.surface, point, source.tolerance)
                .map_err(|_| Error::UncertifiedJunction)?
                .0
        }
    };
    let frame = crate::api::kernel::surface::evaluate_surface_differential(
        &face.surface,
        uv,
        crate::api::kernel::surface::ExactSurfaceDifferentialOptions::default(),
    )
    .map_err(|_| Error::UncertifiedJunction)?;
    match classify_point_distance_f32(point, frame.point, source.tolerance) {
        Ok(PointDistanceRelation::Within) => {}
        Ok(PointDistanceRelation::Outside) => return Ok(None),
        Ok(PointDistanceRelation::Uncertain) | Err(_) => return Err(Error::UncertifiedJunction),
    }
    if let Entry::Vacant(entry) = domains.entry(id) {
        let domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
            &decoded.topology,
            id,
            PCurveDomainOptions {
                tolerance: 1.0e-7,
                max_depth: 12,
            },
        )
        .map_err(|_| Error::UncertifiedJunction)?;
        entry.insert(domain);
    }
    if domains[&id].classify_periodic(uv, rcmg_topo::surface_u_period(&face.surface))
        == ParameterFaceLocation::Outside
    {
        return Ok(None);
    }
    Ok(Some(uv))
}
