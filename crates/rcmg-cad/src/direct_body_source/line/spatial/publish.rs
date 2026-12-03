//! 已证空间计划只追加真实V/E；roots/完整几何/native/命名仍复用原Owner，失败先于分配。
use super::*;
use crate::direct_body_source::{identity, validate};
use alloc::{boxed::Box, vec};
use rcmg_topo::{CurveGeometry, ExactTopologyEntity};

pub(super) fn apply(
    previous: &DirectBodySource,
    mut decoded: DecodedDirectBody,
    endpoints: Endpoints,
    budget: Budget,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, Error> {
    let t = &mut decoded.topology;
    let vertices = core::array::from_fn::<_, 2, _>(|side| {
        endpoints.vertices[side].unwrap_or_else(|| {
            let id = t.add_vertex(endpoints.points[side]);
            t.vertices[id.0].tolerance = previous.tolerance;
            id
        })
    });
    let edge = t.add_edge(
        vertices[0],
        vertices[1],
        CurveGeometry::Line {
            start: endpoints.points[0],
            end: endpoints.points[1],
        },
        (0., 1.),
    );
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots_with_policy(
        t,
        rcmg_topo::exact_validation::ExactBRepRootPolicy::AllowClosedShellRoots,
    )
    .map_err(crate::direct_body_source::DirectBodySourceError::Roots)?;
    super::super::input::check_output_budget(t, roots.roots().len(), previous, budget)?;
    let analytic =
        crate::direct_body_source::direct_body_source_version_capabilities(previous.version)?
            .analytic_curves;
    if analytic {
        validate::analytic_with_roots(t, previous.tolerance, &roots)?;
    } else {
        validate::with_roots(t, previous.tolerance, &roots)?;
    }
    if !roots.roots().contains(&ExactTopologyEntity::Edge(edge)) {
        return Err(Error::UncertifiedJunction);
    }
    let preserved = identity::old_slots(previous)?;
    let next = identity::encode_with_roots(previous, t, roots.roots(), &preserved, allocator)?;
    let evolution = identity::evolution(previous, &next, vec![]);
    Ok(DirectBodyLineEditResult::Changed(Box::new(
        super::super::DirectBodyLineChange {
            endpoint_vertices: vertices.map(|v| next.vertices[v.0].id.clone()),
            inserted_edges: vec![next.edges[edge.0].id.clone()],
            primary_face: None,
            source: next,
            evolution,
        },
    )))
}
