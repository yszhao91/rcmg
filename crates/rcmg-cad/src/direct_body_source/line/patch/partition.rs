//! 原域归属投影到公共共享链；几何求交/链提取/切边/分面均复用唯一公共核。
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};
use rcmg_topo::{
    EdgeId, FaceId,
    planar_arrangement::{PlanarArrangement, planar_region_separator_chains},
};
mod domain;
mod materialize;
pub(super) use materialize::apply;

pub(super) struct Part {
    source: EdgeId,
    ordinal: usize,
    reversed: bool,
}
pub(super) type Splits = Vec<(FaceId, Vec<Part>)>;

pub(super) fn plan(
    prepared: &Prepared,
    patch: &PlanarFacePatch,
    graph: &PlanarArrangement<usize>,
    initial_faces: usize,
    tolerance: f32,
    budget: Budget,
) -> Result<Splits, Error> {
    let new_id = prepared.decoded.topology.edges.len();
    for parameter in [0., 1.] {
        let node = graph
            .half_edges
            .iter()
            .find(|h| h.source_id == new_id && h.parameter_start == parameter)
            .map(|h| h.origin)
            .ok_or(Error::UnsupportedIntersection)?;
        if !domain::endpoint_allowed(prepared, patch, graph, node)? {
            return Err(SourceError::BoundaryCrossing.into());
        }
    }
    let loose = prepared
        .loose
        .iter()
        .map(|id| id.0)
        .collect::<BTreeSet<_>>();
    let curves = prepared
        .inputs
        .iter()
        .map(|c| (c.source_id, &c.curve))
        .collect::<BTreeMap<_, _>>();
    let new_curve = input::line(new_id, prepared.uv).curve;
    let mut candidates = Vec::new();
    for (at, half) in graph.half_edges.iter().enumerate() {
        if at >= half.twin || (half.source_id != new_id && !loose.contains(&half.source_id)) {
            continue;
        }
        let curve = if half.source_id == new_id {
            &new_curve
        } else {
            *curves
                .get(&half.source_id)
                .ok_or(Error::UnsupportedIntersection)?
        };
        let face = domain::span_face(prepared, patch, half, curve, tolerance)?;
        candidates.push((face, at));
    }
    // 桥/共享原子边识别与多域链排序只归Topo；CAD只投影原Face归属。
    let chains =
        planar_region_separator_chains(graph, &candidates, budget.max_arrangement_half_edges)
            .map_err(Error::PlanarChain)?;
    let ordinals = ordinals(graph);
    let mut faces = BTreeSet::new();
    let mut splits = Vec::new();
    for (face, chain) in chains {
        let item = &prepared.decoded.topology.faces[face.0];
        let outer = &prepared.decoded.topology.loops[item.outer_loop.0];
        let first = graph.half_edges[chain[0]].origin;
        let last = graph.half_edges[*chain.last().ok_or(Error::UnsupportedRegion)?].target;
        if !domain::on_loop(graph, first, &outer.edges)
            || !domain::on_loop(graph, last, &outer.edges)
            || !item.inner_loops.is_empty()
            || !faces.insert(face)
            || !chain
                .iter()
                .any(|&at| graph.half_edges[at].source_id == new_id)
        {
            return Err(Error::UnsupportedRegion);
        }
        let parts = chain
            .into_iter()
            .map(|at| {
                let half = &graph.half_edges[at];
                Ok(Part {
                    source: EdgeId(half.source_id),
                    ordinal: *ordinals
                        .get(&at.min(half.twin))
                        .ok_or(Error::UnsupportedIntersection)?,
                    reversed: half.parameter_start > half.parameter_end,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        splits.push((face, parts));
    }
    // 不能以散线成功掩盖原公共分面器尚不能完整表达的闭区。
    if graph.faces.len().checked_sub(initial_faces) != Some(splits.len()) {
        return Err(Error::UnsupportedRegion);
    }
    Ok(splits)
}

/// 原源alpha顺序与公共批切分返回的原方向子边顺序相同；不按坐标重找身份。
fn ordinals(graph: &PlanarArrangement<usize>) -> BTreeMap<usize, usize> {
    let mut rows = BTreeMap::<usize, Vec<(f32, usize)>>::new();
    for (at, half) in graph.half_edges.iter().enumerate() {
        if at < half.twin {
            rows.entry(half.source_id)
                .or_default()
                .push((half.parameter_start.min(half.parameter_end), at));
        }
    }
    let mut result = BTreeMap::new();
    for row in rows.values_mut() {
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (ordinal, &(_, at)) in row.iter().enumerate() {
            result.insert(at, ordinal);
        }
    }
    result
}
