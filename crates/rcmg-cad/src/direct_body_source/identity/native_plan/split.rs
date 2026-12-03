//! 同一TX原生关联细分；旧行保留，新增UV由调用方认证图或原pcurve提供。
use super::*;
pub(in crate::direct_body_source) fn split(
    plans: &mut [Draft],
    topology: &BRepTopology,
    mappings: &BTreeMap<EdgeId, Vec<EdgeId>>,
    mut certified_uv: impl FnMut(DirectBodyPlane, VertexId) -> Result<Option<[f32; 2]>, Error>,
) -> Result<(), Error> {
    for plan in plans {
        let mut vertices = plan.vertices.iter().copied().collect::<BTreeMap<_, _>>();
        let mut edges = Vec::new();
        for (old, curve) in &plan.edges {
            for &id in mappings
                .get(old)
                .map(Vec::as_slice)
                .unwrap_or(core::slice::from_ref(old))
            {
                let e = topology.edges.get(id.0).ok_or(invalid())?;
                for (v, t) in [
                    (e.start_vertex, e.parameter_range.0),
                    (e.end_vertex, e.parameter_range.1),
                ] {
                    if let alloc::collections::btree_map::Entry::Vacant(slot) = vertices.entry(v) {
                        // 只为新关联取证；旧作者UV不得被重新求值或局部图覆盖。
                        let uv = match certified_uv(plan.plane, v)? {
                            Some(uv) => uv,
                            None => curve.evaluate(t).map_err(|_| invalid())?,
                        };
                        slot.insert(uv);
                    }
                }
                edges.push((id, curve.clone()));
            }
        }
        let used = edges
            .iter()
            .flat_map(|(id, _)| {
                let e = &topology.edges[id.0];
                [e.start_vertex, e.end_vertex]
            })
            .collect::<BTreeSet<_>>();
        plan.vertices = vertices
            .into_iter()
            .filter(|(id, _)| used.contains(id))
            .collect();
        plan.edges = edges;
    }
    Ok(())
}
