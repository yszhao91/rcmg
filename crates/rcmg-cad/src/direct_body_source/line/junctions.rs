//! 原Arrangement交点的身份/表示证实；不实现求交或近似焊接。
use super::super::{DirectBodySource, identity};
use super::{
    DirectBodyLineBudget as Budget, DirectBodyLineChange, DirectBodyLineError as Error,
    arrangement::Plan,
    input::{self, Prepared},
};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, VertexId, planar_arrangement::PlanarArrangement};
mod atoms;
pub(super) use atoms::{pending_only, require_atomic};
mod certificate;
pub(super) mod points;
pub(super) mod publish;

pub(super) struct Network {
    // 只由下方完整junction证书结束后构造；来源政策保持显式，不借区域bool或坐标猜资格。
    length_policy: input::LineLengthPolicy,
    points: Vec<XYZ<f32>>,
    uvs: Vec<[f32; 2]>,
    vertices: Vec<Option<VertexId>>,
    cuts: BTreeMap<usize, Vec<(f32, usize)>>,
    new_id: usize,
    new_nodes: [usize; 2],
    aliases: Vec<atoms::PendingAlias>,
    new_geometry: bool,
}

impl Network {
    pub(super) fn is_noop(&self) -> bool {
        !self.new_geometry && self.cuts.keys().all(|id| *id == self.new_id)
    }
}

pub(super) fn apply(
    source: &DirectBodySource,
    prepared: Prepared,
    plan: Plan,
    budget: Budget,
    preserved: &mut identity::Preserved,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineChange, Error> {
    let network = certify(
        &prepared,
        &plan.graph,
        budget,
        source.tolerance,
        false,
        input::LineLengthPolicy::SourceResolution,
    )?;
    publish::apply(
        source,
        prepared,
        network,
        budget,
        preserved,
        allocator,
        |_, _, _| Ok(Vec::new()),
    )
}

pub(super) fn certify(
    prepared: &Prepared,
    graph: &PlanarArrangement<usize>,
    budget: Budget,
    tolerance: f32,
    partitioned_patch: bool,
    length_policy: input::LineLengthPolicy,
) -> Result<Network, Error> {
    let count = graph.half_edges.len() / 2;
    if count > budget.max_plane_edges
        || (matches!(length_policy, input::LineLengthPolicy::SourceResolution) && count > 64)
    {
        return Err(Error::Budget);
    }
    // 原开放网络只发布森林；已有面片分支由完整原排列及唯一分面装配核审核闭区。
    if !partitioned_patch
        && (!graph.faces.is_empty()
            || graph.open_components == 0
            || count.checked_add(graph.open_components) != Some(graph.nodes.len()))
    {
        return Err(Error::UnsupportedRegion);
    }
    let new_id = prepared.decoded.topology.edges.len();
    let mut curves = prepared
        .inputs
        .iter()
        .map(|input| {
            let crate::constraints::ParametricCurve::Line { start, end } = &input.curve else {
                return Err(Error::UnsupportedIntersection);
            };
            Ok((input.source_id, [[start.x, start.y], [end.x, end.y]]))
        })
        .collect::<Result<BTreeMap<_, _>, Error>>()?;
    curves.insert(new_id, prepared.uv);
    let certificate::Certified {
        points,
        vertices,
        parameters,
    } = certificate::build(prepared, graph, &curves, budget, tolerance, new_id)?;
    let projection = points::Projection { prepared, new_id };
    let crate::direct_body_source::planar_lines::Spans {
        rows: spans,
        cuts,
        endpoints,
    } = crate::direct_body_source::planar_lines::spans(
        &projection,
        graph,
        &curves,
        &parameters,
        &points,
        budget,
        |points| length_policy.certify(points, tolerance),
    )?;
    let mut new_geometry = false;
    for (at, half) in graph.half_edges.iter().enumerate() {
        if at < half.twin {
            new_geometry |= pending_only(graph, at, new_id)?;
        }
    }
    let new_nodes = endpoints
        .get(&new_id)
        .copied()
        .ok_or(Error::UnsupportedIntersection)?;
    let aliases = atoms::pending_aliases(graph, &spans, new_id)?;
    Ok(Network {
        length_policy,
        uvs: graph.nodes.iter().map(|n| n.point).collect(),
        points,
        vertices,
        cuts,
        new_id,
        new_nodes,
        aliases,
        new_geometry,
    })
}

pub(super) use crate::direct_body_source::planar_lines::numeric::affine;

use crate::direct_body_source::planar_lines::Span;
