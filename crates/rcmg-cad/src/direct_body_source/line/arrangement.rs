//! 复用原增量排列；只验证首片端点/出现位置能否无歧义映射回作者身份。
use super::{DirectBodyLineBudget as Budget, DirectBodyLineError as Error, input};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_topo::{
    VertexId,
    planar_arrangement::{
        PlanarArrangement, PlanarArrangementCache, PlanarArrangementCurve,
        PlanarArrangementOptions, PlanarCurveChange, PlanarDiagnosticCode,
    },
};

pub(super) struct Plan {
    pub graph: PlanarArrangement<usize>,
    pub vertices: [Option<VertexId>; 2],
    pub boundary: Option<Vec<usize>>,
    pub network: bool,
}

pub(super) fn plan(prepared: &input::Prepared, budget: Budget) -> Result<Plan, Error> {
    let mut cache = initial(&prepared.inputs, prepared.parameter_tolerance)?;
    let new_id = prepared.decoded.topology.edges.len();
    let new = input::line(new_id, prepared.uv);
    let mut curves = prepared
        .inputs
        .iter()
        .map(|i| (i.source_id, &i.curve))
        .collect::<BTreeMap<_, _>>();
    curves.insert(new_id, &new.curve);
    cache.update([PlanarCurveChange::Upsert(new.clone())]);
    let graph = cache.arrangement();
    diagnostics(graph)?;
    if graph.half_edges.len() > budget.max_arrangement_half_edges {
        return Err(Error::Budget);
    }
    let network = graph.nodes.iter().any(|n| n.outgoing.len() > 2)
        || graph.half_edges.iter().any(|edge| {
            !matches!(edge.parameter_start, 0.0 | 1.0) || !matches!(edge.parameter_end, 0.0 | 1.0)
        });
    if network {
        if !graph.faces.is_empty() || cache.component_count() != graph.open_components {
            return Err(Error::UnsupportedRegion);
        }
        return Ok(Plan {
            graph: graph.clone(),
            vertices: [None; 2],
            boundary: None,
            network: true,
        });
    }
    let mut occurrences = BTreeMap::<usize, Vec<usize>>::new();
    for (at, edge) in graph.half_edges.iter().enumerate() {
        if !matches!(edge.parameter_start, 0.0 | 1.0) || !matches!(edge.parameter_end, 0.0 | 1.0) {
            return Err(Error::UnsupportedIntersection);
        }
        let curve = curves
            .get(&edge.source_id)
            .ok_or(Error::UnsupportedRegion)?;
        if graph.nodes[edge.origin].point != curve.point(edge.parameter_start) {
            return Err(Error::UncertifiedJunction);
        }
        if at < edge.twin {
            occurrences.entry(edge.source_id).or_default().push(at);
        }
    }
    // 非网络支路仍只复用完整边；内部参数/分叉已转唯一batch适配，不在此猜切分。
    if occurrences.len() != curves.len() || occurrences.values().any(|v| v.len() != 1) {
        return Err(Error::UnsupportedIntersection);
    }
    let half = &graph.half_edges[occurrences[&new_id][0]];
    let nodes = if half.parameter_start == 0.0 {
        [half.origin, half.target]
    } else {
        [half.target, half.origin]
    };
    let mut vertices = [None; 2];
    for (side, node) in nodes.into_iter().enumerate() {
        for at in &graph.nodes[node].outgoing {
            let occurrence = &graph.half_edges[*at];
            if occurrence.source_id == new_id {
                continue;
            }
            let edge = &prepared.decoded.topology.edges[occurrence.source_id];
            let vertex = if occurrence.parameter_start == 0.0 {
                edge.start_vertex
            } else {
                edge.end_vertex
            };
            if vertices[side].is_some_and(|old| old != vertex)
                || prepared.decoded.topology.vertices[vertex.0].point != prepared.points[side]
            {
                return Err(Error::UncertifiedJunction);
            }
            vertices[side] = Some(vertex);
        }
    }
    let closed = cache
        .component_count()
        .checked_sub(graph.open_components)
        .ok_or(Error::UnsupportedRegion)?;
    let boundary = match (closed, graph.faces.as_slice()) {
        (0, []) => None,
        (1, [face]) if face.inner_cycles.is_empty() => {
            let cycle = &graph.cycles[face.outer_cycle];
            if !cycle.source_ids.contains(&new_id)
                || cycle.source_ids.len() != cycle.half_edge_ids.len()
                || cycle
                    .node_ids
                    .iter()
                    .any(|node| graph.nodes[*node].outgoing.len() != 2)
            {
                return Err(Error::UnsupportedRegion);
            }
            Some(cycle.half_edge_ids.clone())
        }
        _ => return Err(Error::UnsupportedRegion),
    };
    Ok(Plan {
        graph: graph.clone(),
        vertices,
        boundary,
        network: false,
    })
}

/// 原始开放线网资格，Root只读预检与提交计划共享这一正文。
pub(super) fn initial(
    inputs: &[rcmg_topo::planar_arrangement::PlanarCurveInput<
        usize,
        crate::constraints::ParametricCurve,
    >],
    tolerance: f32,
) -> Result<PlanarArrangementCache<usize, crate::constraints::ParametricCurve>, Error> {
    let cache = PlanarArrangementCache::build(
        inputs.iter().cloned(),
        PlanarArrangementOptions {
            tolerance,
            ..Default::default()
        },
    );
    diagnostics(cache.arrangement())?;
    if !cache.arrangement().faces.is_empty()
        || cache.component_count() != cache.arrangement().open_components
    {
        return Err(Error::UnsupportedRegion);
    }
    Ok(cache)
}

pub(super) fn diagnostics(graph: &PlanarArrangement<usize>) -> Result<(), Error> {
    if graph
        .diagnostics
        .iter()
        .any(|d| d.code != PlanarDiagnosticCode::OpenComponent)
    {
        return Err(Error::Arrangement(graph.diagnostics.clone()));
    }
    Ok(())
}
