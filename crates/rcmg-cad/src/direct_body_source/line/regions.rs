//! Root/Face共同的平面原生线网排列与区域重建；同一原junction/TX/publish事务。
use super::super::{DirectBodySource, DirectBodySourceError as SourceError, identity};
use super::{
    DirectBodyLineBudget as Budget, DirectBodyLineEditResult, DirectBodyLineError as Error,
    arrangement, input, junctions,
};
use alloc::{string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::FaceId;
mod connections;
mod domains;
mod facts;
pub use facts::{DirectBodyPlanarLineEdge, DirectBodyPlanarLineScope, DirectBodyPlanarLineVertex};
mod materialize;
mod ownership;
mod scope;
pub(super) use scope::Catalog as Scope;
pub(super) fn insert(
    source: &DirectBodySource,
    scope: Scope,
    uv: [[f32; 2]; 2],
    ids: [Option<&str>; 2],
    budget: Budget,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, Error> {
    let domains = domains::Domains::new(&scope, source.tolerance, budget)?;
    let Some(scope::Work {
        prepared,
        cache,
        domains,
        faces,
    }) = scope.affected(domains, uv, ids, source.tolerance, budget)?
    else {
        return Ok(DirectBodyLineEditResult::NoOp);
    };
    let original_roots = prepared.decoded.roots.clone();
    let new_id = prepared.decoded.topology.edges.len();
    let line = input::line(new_id, prepared.uv);
    let mut native_curves = prepared
        .native_curves
        .as_ref()
        .ok_or(Error::UncertifiedJunction)?
        .clone();
    native_curves.insert(
        rcmg_topo::EdgeId(new_id),
        rcmg_topo::ParametricCurve2D::Line {
            origin: prepared.uv[0],
            direction: core::array::from_fn(|i| prepared.uv[1][i] - prepared.uv[0][i]),
        },
    );
    let graph = cache.arrangement();
    arrangement::diagnostics(graph)?;
    if graph.half_edges.len() > budget.max_arrangement_half_edges {
        return Err(Error::Budget);
    }
    let network = junctions::certify(
        &prepared,
        graph,
        budget,
        source.tolerance,
        true,
        input::LineLengthPolicy::RepresentedNonzero,
    )?;
    if network.is_noop() {
        return Ok(DirectBodyLineEditResult::NoOp);
    }
    let mut inputs = prepared.inputs.clone();
    inputs.push(line);
    let boundaries = boundaries(&inputs, graph, budget)?;
    let owners = domains.owners(graph, budget)?;
    let mut preserved = identity::old_slots(source)?;
    let region_plan = materialize::Plan {
        old_faces: &faces,
        owners: &owners,
        domains: &domains,
        graph,
        boundaries: &boundaries,
        new_id,
        budget,
        original_roots: &original_roots,
        native_curves: &native_curves,
    };
    let change = junctions::publish::apply_with_regions(
        source,
        prepared,
        network,
        budget,
        &mut preserved,
        allocator,
        |topology, _, mappings, aliases| {
            materialize::apply(topology, mappings, aliases, &region_plan)
        },
    )?;
    Ok(DirectBodyLineEditResult::Changed(alloc::boxed::Box::new(
        change,
    )))
}

fn boundaries(
    inputs: &[rcmg_topo::planar_arrangement::PlanarCurveInput<
        usize,
        crate::constraints::ParametricCurve,
    >],
    graph: &rcmg_topo::planar_arrangement::PlanarArrangement<usize>,
    budget: Budget,
) -> Result<Vec<rcmg_topo::planar_arrangement::PlanarRegionBoundary>, Error> {
    rcmg_topo::planar_arrangement::planar_region_boundaries(
        inputs,
        graph,
        budget.max_source_elements,
    )
    .map_err(|error| match error {
        rcmg_topo::planar_arrangement::PlanarRegionBoundaryError::Budget => Error::Budget,
        rcmg_topo::planar_arrangement::PlanarRegionBoundaryError::Uncertified => {
            Error::RegionClassification("boundaries.Uncertified: 净区域边界或原参数资格未通过")
        }
    })
}

pub(in crate::direct_body_source) use scope::parameters::Parameters as RepartitionParameters;
