//! 同一Line事件的native证明：DCEL节点→原TX稠密映射→同一压实映射→稳定声明。
use super::*;
use crate::direct_body_source::{
    DirectBodyPlane, identity::native_plan, native_parameters::NativeParameterDraft as Draft,
};
use rcmg_topo::{ParametricCurve2D, VertexId};

pub(super) struct Plan {
    pub drafts: Vec<Draft>,
    plane: DirectBodyPlane,
    curves: BTreeMap<EdgeId, ParametricCurve2D>,
}
pub(super) fn prepare(
    previous: &DirectBodySource,
    prepared: &Prepared,
) -> Result<Option<Plan>, Error> {
    let Some(curves) = &prepared.native_curves else {
        return Ok(None);
    };
    let mut curves = curves.clone();
    curves.insert(
        EdgeId(prepared.decoded.topology.edges.len()),
        ParametricCurve2D::Line {
            origin: prepared.uv[0],
            direction: core::array::from_fn(|i| prepared.uv[1][i] - prepared.uv[0][i]),
        },
    );
    let xyz = |p: rcmg_core::XYZ<f32>| [p.x, p.y, p.z];
    Ok(Some(Plan {
        drafts: native_plan::retained(
            previous,
            &prepared.decoded.topology,
            &identity::old_slots(previous)?,
        )?,
        plane: DirectBodyPlane {
            origin: xyz(prepared.plane.origin),
            u_axis: xyz(prepared.plane.u_axis),
            v_axis: xyz(prepared.plane.v_axis),
        },
        curves,
    }))
}
pub(super) fn after_split(
    plan: &mut Option<Plan>,
    topology: &BRepTopology,
    mappings: &SourceEdges,
    node_vertices: &[Option<VertexId>],
    node_uvs: &[[f32; 2]],
) -> Result<(), Error> {
    let Some(plan) = plan else { return Ok(()) };
    if node_vertices.len() != node_uvs.len() {
        return Err(Error::UncertifiedJunction);
    }
    let mut nodes = BTreeMap::new();
    for (vertex, uv) in node_vertices.iter().zip(node_uvs) {
        let id = vertex.ok_or(Error::UncertifiedJunction)?;
        if nodes.insert(id, *uv).is_some_and(|old| old != *uv) {
            return Err(Error::UncertifiedJunction);
        }
    }
    let key = crate::direct_body_source::types::native_plane_key(plan.plane);
    native_plan::split(&mut plan.drafts, topology, mappings, |plane, vertex| {
        if crate::direct_body_source::types::native_plane_key(plane) == key {
            Ok(Some(*nodes.get(&vertex).ok_or_else(native_plan::invalid)?))
        } else {
            // 其它Frame的新增关联仍沿原pcurve/native参数，不借工作Plane的UV。
            Ok(None)
        }
    })?;
    let at = match plan
        .drafts
        .iter()
        .position(|p| crate::direct_body_source::types::native_plane_key(p.plane) == key)
    {
        Some(at) => at,
        None => {
            plan.drafts.push(Draft {
                plane: plan.plane,
                vertices: Vec::new(),
                edges: Vec::new(),
            });
            plan.drafts.len() - 1
        }
    };
    // 完整retained计划是底表；局部K只补缺失行，不替换同Plane的远处作者事实。
    let draft = &mut plan.drafts[at];
    let mut edges = draft
        .edges
        .iter()
        .map(|(id, _)| *id)
        .collect::<alloc::collections::BTreeSet<_>>();
    let mut vertices = draft
        .vertices
        .iter()
        .map(|(id, _)| *id)
        .collect::<alloc::collections::BTreeSet<_>>();
    for (old, curve) in &plan.curves {
        for &id in mappings
            .get(old)
            .map(Vec::as_slice)
            .unwrap_or(core::slice::from_ref(old))
        {
            if !edges.insert(id) {
                // 已有pcurve保原支撑/trim关系，不能被局部working Line重新参数化。
                continue;
            }
            let edge = topology.edges.get(id.0).ok_or(Error::UncertifiedJunction)?;
            draft.edges.push((id, curve.clone()));
            for vertex in [edge.start_vertex, edge.end_vertex] {
                if vertices.insert(vertex) {
                    draft.vertices.push((
                        vertex,
                        *nodes.get(&vertex).ok_or(Error::UncertifiedJunction)?,
                    ));
                }
            }
        }
    }
    Ok(())
}
pub(super) fn encode(
    plan: Plan,
    previous: &DirectBodySource,
    topology: &BRepTopology,
    roots: &[rcmg_topo::ExactTopologyEntity],
    preserved: &identity::Preserved,
    budget: Budget,
    allocate: &mut impl FnMut() -> String,
) -> Result<DirectBodySource, Error> {
    let count = rcmg_topo::exact_brep_entry_count(topology)
        .map_err(|_| Error::Budget)?
        .checked_add(roots.len())
        .and_then(|n| n.checked_add(previous.analytic_curves.as_ref().map_or(0, Vec::len)))
        .and_then(|n| n.checked_add(native_plan::entry_count(&plan.drafts).ok()?))
        .ok_or(Error::Budget)?;
    if count > budget.max_source_elements {
        return Err(Error::Budget);
    }
    Ok(identity::encode_native_with_roots(
        previous,
        topology,
        roots,
        preserved,
        plan.drafts,
        allocate,
    )?)
}

#[cfg(all(test, feature = "std"))]
#[path = "native/tests.rs"]
mod tests;
