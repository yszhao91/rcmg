//! 公共候选、替换与唯一发布胶水；策略只提供获证Region和真实谱系。
use super::*;
pub(super) struct Application {
    pub(super) selected: FaceId,
    pub(super) candidate: split::Candidate,
    pub(super) changes: lineage::Changes,
    pub(super) replacement: BTreeMap<FaceId, Vec<FaceId>>,
}
pub(super) fn begin(
    decoded: &DecodedDirectBody,
    extruded: &crate::ExactExtrudeResult,
    plan: &Plan,
    tolerance: f32,
    selected: FaceId,
) -> Result<Application, Error> {
    let offset = decoded.topology.edges.len();
    let candidate = split::build(decoded, extruded, plan, tolerance)?;
    let mut changes = lineage::Changes::default();
    for (&old, children) in &candidate.mappings {
        if old.0 < offset {
            changes.record(
                DirectBodyElementKind::Edge,
                old.0,
                children.iter().map(|id| id.0).collect(),
            );
        }
    }
    // 本首片不重接被其它交点再次切开的cap，保完整父Edge演化的一对一证据。
    if extruded.edges.iter().any(|e| {
        candidate
            .mappings
            .contains_key(&EdgeId(offset + e.top_edge.0))
    }) {
        return Err(Error::OpenShellPullUnsupported(
            "本片未获顶盖边再次细分的父子演化证据",
        ));
    }
    Ok(Application {
        selected,
        candidate,
        changes,
        replacement: BTreeMap::new(),
    })
}
/// 只替换明确原Face，整原壁消失仍是本首片未授权能力。
pub(super) fn replace(
    app: &mut Application,
    old: FaceId,
    targets: Vec<FaceId>,
) -> Result<(), Error> {
    if targets.is_empty() {
        return Err(Error::OpenShellPullUnsupported("本片不授权整原壁消失"));
    }
    if app.replacement.insert(old, targets).is_some() {
        return Err(Error::InvalidTopology("同一原Face重复替换"));
    }
    Ok(())
}
pub(super) fn finish(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    extruded: &crate::ExactExtrudeResult,
    plan: Plan,
    app: Application,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    let Application {
        selected,
        mut candidate,
        mut changes,
        mut replacement,
    } = app;
    let offset = decoded.topology.edges.len();
    let cap = regions::cap(
        &mut candidate.topology,
        extruded,
        offset,
        &candidate.mappings,
        &plan.patch,
        source.tolerance,
    )?;
    if cap.faces.len() != 1 {
        return Err(Error::InvalidTopology("顶盖装配未给唯一Face"));
    }
    replacement.insert(selected, cap.faces.clone());
    changes.cap(
        decoded,
        prepared,
        extruded,
        selected,
        &cap,
        &candidate.vertices,
    )?;
    let mut faces = Vec::new();
    for old in &decoded.topology.shells[0].faces {
        if let Some(rows) = replacement.get(old) {
            faces.extend(rows);
        } else {
            faces.push(*old);
        }
    }
    candidate.topology.shells[0].faces = faces;
    publish::finish(
        source,
        decoded,
        prepared,
        extruded,
        publish::Publication {
            plan,
            candidate,
            changes,
            primary: cap.faces[0],
        },
        allocator,
    )
}

pub(in crate::direct_body_source::open_pull) fn run(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    extruded: &crate::ExactExtrudeResult,
    selected: FaceId,
    plan: Plan,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    let mut app = begin(decoded, extruded, &plan, source.tolerance, selected)?;
    for group in &plan.groups {
        let report = regions::group(
            &mut app.candidate.topology,
            group,
            &app.candidate.mappings,
            source.tolerance,
        )?;
        app.changes.faces(&decoded.topology, group, &report)?;
        for &old in &group.old {
            let targets = group
                .cells
                .retained
                .iter()
                .zip(&report.faces)
                .filter_map(|(cell, &id)| (cell.source == old).then_some(id))
                .collect();
            replace(&mut app, old, targets)?;
        }
    }
    finish(source, decoded, prepared, extruded, plan, app, allocator)
}
