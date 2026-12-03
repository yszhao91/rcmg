//! 原Line入口的同源共面面片适配；不复制求交、身份证书、切边或分面算法。
use super::super::{DirectBodySource, DirectBodySourceError as SourceError, identity};
use super::arrangement::diagnostics;
use super::{
    DirectBodyLineBudget as Budget, DirectBodyLineChange, DirectBodyLineEditResult,
    DirectBodyLineError as Error,
    context::Context,
    input::{self, FaceDomain, Prepared},
    junctions,
};
use alloc::{string::String, vec::Vec};
use rcmg_topo::{
    PlanarFacePatch,
    planar_arrangement::{PlanarArrangementCache, PlanarArrangementOptions, PlanarCurveChange},
};
mod partition;

pub(super) fn insert(
    source: &DirectBodySource,
    face_id: &str,
    uv: [[f32; 2]; 2],
    budget: Budget,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, Error> {
    let context = Context::from_budget_checked_source(source, face_id)?;
    let patch = patch(&context, budget)?;
    let prepared = prepare(context, &patch, source.tolerance, uv, budget)?;
    let options = PlanarArrangementOptions {
        tolerance: prepared.parameter_tolerance,
        ..Default::default()
    };
    input::check_insertion_budget(prepared.inputs.len(), budget)?;
    let mut cache = PlanarArrangementCache::build(prepared.inputs.clone(), options);
    diagnostics(cache.arrangement())?;
    let initial_faces = cache.arrangement().faces.len();
    let new_id = prepared.decoded.topology.edges.len();
    cache.update([PlanarCurveChange::Upsert(input::line(new_id, prepared.uv))]);
    let graph = cache.arrangement();
    diagnostics(graph)?;
    if graph.half_edges.len() > budget.max_arrangement_half_edges {
        return Err(Error::Budget);
    }
    // 唯一原证书认证全部原子段的源参数、空间点及稳定Vertex关系，允许已有面环。
    let network = junctions::certify(
        &prepared,
        graph,
        budget,
        source.tolerance,
        true,
        input::LineLengthPolicy::SourceResolution,
    )?;
    let splits = partition::plan(
        &prepared,
        &patch,
        graph,
        initial_faces,
        source.tolerance,
        budget,
    )?;
    let mut preserved = identity::old_slots(source)?;
    let tolerance = source.tolerance;
    let change: DirectBodyLineChange = junctions::publish::apply(
        source,
        prepared,
        network,
        budget,
        &mut preserved,
        allocator,
        |topology, _, mappings| partition::apply(topology, mappings, &splits, tolerance),
    )?;
    Ok(DirectBodyLineEditResult::Changed(alloc::boxed::Box::new(
        change,
    )))
}

fn prepare(
    context: Context,
    patch: &PlanarFacePatch,
    tolerance: f32,
    uv: [[f32; 2]; 2],
    budget: Budget,
) -> Result<Prepared, Error> {
    let points = uv
        .map(|p| context.plane.origin + context.plane.u_axis * p[0] + context.plane.v_axis * p[1]);
    if points
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return Err(Error::NonFiniteInput);
    }
    input::certify_length(points, tolerance)?;
    let represented = [context.project(points[0])?, context.project(points[1])?];
    let count = patch
        .edges()
        .len()
        .checked_add(context.loose.len())
        .ok_or(Error::Budget)?;
    input::check_insertion_budget(count, budget)?;
    let ids = patch.edges().iter().chain(context.loose.iter());
    let inputs = ids
        .map(|&id| {
            context.edge_input(id, tolerance, |old| {
                input::certify_endpoint_separation(old, points, tolerance)
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let Context {
        decoded,
        face,
        plane,
        domain,
        domain_options,
        loose,
        parameter_tolerance,
        ..
    } = context;
    Ok(Prepared {
        decoded,
        face_domain: Some(FaceDomain {
            face,
            domain,
            domain_options,
        }),
        plane,
        inputs,
        loose,
        points,
        uv: represented,
        parameter_tolerance,
        native_curves: None,
    })
}

fn patch(context: &Context, budget: Budget) -> Result<PlanarFacePatch, Error> {
    PlanarFacePatch::build(
        &context.decoded.topology,
        context.face,
        context.domain_options,
        budget.max_source_elements,
        budget.max_plane_edges.min(64),
    )
    .map_err(Error::PlanarPatch)
}

/// 上下文查询可认原内分隔边上的散根，但不承诺任意下一笔/闭区的可发布性。
pub(super) fn check_context(context: Context, tolerance: f32, budget: Budget) -> Result<(), Error> {
    let patch = patch(&context, budget)?;
    let count = patch
        .edges()
        .len()
        .checked_add(context.loose.len())
        .ok_or(Error::Budget)?;
    input::check_insertion_budget(count, budget)?;
    let inputs = patch
        .edges()
        .iter()
        .chain(context.loose.iter())
        .map(|&id| context.edge_input(id, tolerance, |_| Ok(())))
        .collect::<Result<Vec<_>, _>>()?;
    input::check_insertion_budget(inputs.len(), budget)?;
    let cache = PlanarArrangementCache::build(
        inputs,
        PlanarArrangementOptions {
            tolerance: context.parameter_tolerance,
            ..Default::default()
        },
    );
    diagnostics(cache.arrangement())?;
    for half in &cache.arrangement().half_edges {
        if context.loose.iter().any(|id| id.0 == half.source_id) {
            let first = cache.arrangement().nodes[half.origin].point;
            let second = cache.arrangement().nodes[half.target].point;
            let midpoint =
                core::array::from_fn(|axis| first[axis] + (second[axis] - first[axis]) * 0.5);
            if patch
                .strict_face_at(midpoint)
                .map_err(Error::PlanarPatch)?
                .is_none()
            {
                return Err(SourceError::BoundaryCrossing.into());
            }
        }
    }
    Ok(())
}
