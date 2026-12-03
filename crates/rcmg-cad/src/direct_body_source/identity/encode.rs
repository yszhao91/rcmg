//! 稳定命名和codec唯一正文；native计划在任何持久ID请求前完成认证。
use super::*;
use crate::direct_body_source::{
    native_parameters::{self, NativeParameterDraft},
    roots, validate,
};

pub(super) fn encode_using(
    previous: &DirectBodySource,
    topology: &BRepTopology,
    explicit_roots: Option<&[rcmg_topo::ExactTopologyEntity]>,
    preserved: &Preserved,
    allocator: &mut impl FnMut() -> String,
    analytic: bool,
    native: Option<Vec<NativeParameterDraft>>,
) -> Result<DirectBodySource, Error> {
    let native = match native {
        Some(plans) => Some(plans),
        None if direct_body_source_version_capabilities(previous.version)?.native_parameters => {
            let mut plans = native_plan::retained(previous, topology, preserved)?;
            native_plan::include_faces(&mut plans, topology, previous, preserved)?;
            Some(plans)
        }
        None => None,
    };
    if let Some(plans) = &native {
        native_parameters::certify_drafts(topology, plans, previous.tolerance)?;
    }
    let prior = index::build(previous)?;
    let mut used = index::all_ids(previous)
        .map(String::from)
        .collect::<BTreeSet<_>>();
    let mut output_ids = BTreeSet::new();
    let mut ids = Vec::new();
    use DirectBodyElementKind::*;
    for (kind, count) in [
        (Vertex, topology.vertices.len()),
        (Edge, topology.edges.len()),
        (Loop, topology.loops.len()),
        (Face, topology.faces.len()),
        (Shell, topology.shells.len()),
        (Solid, topology.solids.len()),
    ] {
        for at in 0..count {
            let id = if let Some(id) = preserved.get(&(kind, at)) {
                if !prior.get(id).is_some_and(|old| old.kind == kind) {
                    return Err(Error::InvalidStableId(id.clone()));
                }
                id.clone()
            } else {
                index::allocate_one(allocator, &mut used)?
            };
            if !output_ids.insert(id.clone()) {
                return Err(Error::InvalidStableId(id));
            }
            ids.push(id);
        }
    }
    let mut ids = ids.into_iter();
    let mut late_error = None;
    let mut next = {
        let mut allocate = || match ids.next() {
            Some(id) => id,
            None => match index::allocate_one(allocator, &mut used) {
                Ok(id) => id,
                Err(error) => {
                    late_error = Some(error);
                    String::new()
                }
            },
        };
        if analytic {
            let ownership = roots::explicit_ownership(topology, explicit_roots)?;
            validate::analytic_with_roots(topology, previous.tolerance, &ownership)?;
            crate::direct_body_source::encode::tables(
                topology,
                previous.tolerance,
                ownership.roots(),
                &mut allocate,
                Some(previous),
                true,
            )?
        } else {
            match explicit_roots {
                Some(roots) => DirectBodySource::from_brep_with_roots(
                    topology,
                    previous.tolerance,
                    roots,
                    &mut allocate,
                )?,
                None => DirectBodySource::from_brep(topology, previous.tolerance, &mut allocate)?,
            }
        }
    };
    if let Some(error) = late_error {
        return Err(error);
    }
    if let Some(plans) = native {
        native_plan::install(previous, &mut next, &plans, allocator)?;
    }
    Ok(next)
}
