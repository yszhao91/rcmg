//! 原native计划与roots压实/稳定ID唯一发布器；失败不触外部allocator。
use super::*;
use crate::direct_body_source::{identity::native_plan, types::native_plane_key};
use rcmg_topo::{compact_exact_brep_from_roots, exact_validation::ExactBRepRootPolicy};
pub(super) struct Publication {
    pub plan: Plan,
    pub candidate: split::Candidate,
    pub changes: lineage::Changes,
    pub primary: FaceId,
}
pub(super) fn finish(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    extruded: &crate::ExactExtrudeResult,
    publication: Publication,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    let Publication {
        plan,
        mut candidate,
        changes,
        primary,
    } = publication;
    let budget = Budget::default();
    let old_slots = identity::old_slots(source)?;
    let mut native = native_plan::retained(source, &decoded.topology, &old_slots)?;
    let mut uv_by_frame = BTreeMap::new();
    for group in &plan.groups {
        let xyz = |p: XYZ<f32>| [p.x, p.y, p.z];
        let key = native_plane_key(DirectBodyPlane {
            origin: xyz(group.plane.origin),
            u_axis: xyz(group.plane.u_axis),
            v_axis: xyz(group.plane.v_axis),
        });
        let rows = uv_by_frame.entry(key).or_insert_with(BTreeMap::new);
        for (node, &key) in group.certificate.vertices.iter().enumerate() {
            let vertex = split::key(
                key.ok_or_else(|| partition_error(LineError::UncertifiedJunction))?,
                &candidate.vertices,
            );
            let uv = group.graph.nodes[node].point;
            if rows.insert(vertex, uv).is_some_and(|old| old != uv) {
                return Err(partition_error(LineError::UncertifiedJunction));
            }
        }
    }
    native_plan::split(
        &mut native,
        &candidate.topology,
        &candidate.mappings,
        |plane, vertex| {
            Ok(uv_by_frame
                .get(&native_plane_key(plane))
                .and_then(|rows| rows.get(&vertex))
                .copied())
        },
    )?;
    let mut preserved = old_slots;
    for &(kind, old) in changes.0.keys() {
        preserved.remove(&(kind, old));
    }
    let report = compact_exact_brep_from_roots(
        &mut candidate.topology,
        &decoded.roots,
        ExactBRepRootPolicy::AllowClosedShellRoots,
        budget.max_source_elements,
    )
    .map_err(|e| Error::SurfaceWork(Box::new(e)))?;
    // 整个被移动的base端口只能由top谱系替代；仍被其它材料/显式root使用时不猜身份拆分。
    for row in &extruded.edges {
        let id = prepared
            .start_vertices
            .get(&row.source_name)
            .and_then(|id| decoded.index.get(id))
            .ok_or(Error::InvalidTopology("移动base身份失效"))?;
        if report.map.vertices[id.index].is_some() {
            return Err(Error::OpenShellPullUnsupported(
                "被移动base仍由其它材料或root拥有",
            ));
        }
    }
    preserved = identity::remap_preserved(&preserved, &report.map)?;
    native_plan::remap(&mut native, &report.map);
    native_plan::include_faces(&mut native, &candidate.topology, source, &preserved)?;
    let primary = report
        .map
        .faces
        .get(primary.0)
        .copied()
        .flatten()
        .ok_or(Error::InvalidTopology("主cap未进入最终root"))?;
    let roots = &report.roots;
    let ownership =
        crate::direct_body_source::roots::explicit_ownership(&candidate.topology, Some(roots))?;
    crate::direct_body_source::validate::analytic_with_roots(
        &candidate.topology,
        source.tolerance,
        &ownership,
    )?;
    crate::direct_body_source::native_parameters::certify_drafts(
        &candidate.topology,
        &native,
        source.tolerance,
    )?;
    let total = rcmg_topo::exact_brep_entry_count(&candidate.topology)
        .map_err(|_| partition_error(LineError::Budget))?
        .checked_add(roots.len())
        .and_then(|n| n.checked_add(native_plan::entry_count(&native).ok()?))
        .ok_or_else(|| partition_error(LineError::Budget))?;
    if total > budget.max_source_elements {
        return Err(partition_error(LineError::Budget));
    }
    changes.certify(source, &report.map)?;
    let next = identity::encode_native_with_roots(
        source,
        &candidate.topology,
        roots,
        &preserved,
        native,
        allocator,
    )?;
    let modified = changes.modified(source, &next, &report.map)?;
    let primary_face = next.faces[primary.0].id.clone();
    let evolution = identity::evolution(source, &next, modified);
    Ok(DirectBodyEditResult {
        source: next,
        evolution,
        primary_face,
    })
}
