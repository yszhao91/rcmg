//! 一份候选统一追加真实extrude端口并批切；所有Plane复用同一Vertex/Edge来源。
use super::*;
use rcmg_topo::{
    CertifiedLineSpacing, EdgeSplitBudget, EdgeSplitRequest, EdgeSplitVertex, EdgeSplitVertexPoint,
    split_brep_edges_with_spacing,
};
pub(super) struct Candidate {
    pub topology: BRepTopology,
    pub vertices: Vec<VertexId>,
    pub mappings: BTreeMap<EdgeId, Vec<EdgeId>>,
}
pub(super) fn key(key: project::Key, tool: &[VertexId]) -> VertexId {
    match key {
        project::Key::Original(v) => v,
        project::Key::Tool(v) => tool[v.0],
    }
}
pub(super) fn build(
    decoded: &DecodedDirectBody,
    extruded: &crate::ExactExtrudeResult,
    plan: &Plan,
    tolerance: f32,
) -> Result<Candidate, Error> {
    let budget = Budget::default();
    let old = &decoded.topology;
    let tool = &extruded.topology;
    let count = rcmg_topo::exact_brep_entry_count(old)
        .map_err(|_| partition_error(LineError::Budget))?
        .checked_add(tool.vertices.len())
        .and_then(|n| n.checked_add(tool.edges.len()))
        .ok_or_else(|| partition_error(LineError::Budget))?;
    if count > budget.max_source_elements {
        return Err(partition_error(LineError::Budget));
    }
    let mut topology = old.clone();
    let mut vertices = Vec::with_capacity(tool.vertices.len());
    for v in &tool.vertices {
        let id = if let Some(&id) = plan.base.get(&v.id) {
            id
        } else {
            let id = topology.add_vertex(v.point);
            topology.vertices[id.0].tolerance = tolerance;
            id
        };
        vertices.push(id);
    }
    for e in &tool.edges {
        let id = topology.add_edge(
            vertices[e.start_vertex.0],
            vertices[e.end_vertex.0],
            e.curve.clone(),
            e.parameter_range,
        );
        if id.0 != old.edges.len() + e.id.0 {
            return Err(Error::InvalidTopology("工具来源追加槽失配"));
        }
    }
    let mut cuts = BTreeMap::<EdgeId, BTreeMap<u32, (f32, VertexId)>>::new();
    for g in &plan.groups {
        for (&id, rows) in &g.cuts {
            let dst = cuts.entry(EdgeId(id)).or_default();
            for &(parameter, node) in rows {
                let pinned = g.certificate.vertices[node]
                    .ok_or_else(|| partition_error(LineError::UncertifiedJunction))?;
                let vertex = key(pinned, &vertices);
                if dst
                    .insert(parameter.to_bits(), (parameter, vertex))
                    .is_some_and(|(_, old)| old != vertex)
                {
                    return Err(partition_error(LineError::UncertifiedJunction));
                }
            }
        }
    }
    let cuts = cuts
        .into_iter()
        .map(|(edge, rows)| {
            let mut rows = rows.into_values().collect::<Vec<_>>();
            rows.sort_by(|a, b| a.0.total_cmp(&b.0));
            if topology.edges[edge.0].parameter_range.0 > topology.edges[edge.0].parameter_range.1 {
                rows.reverse();
            }
            (
                edge,
                rows.into_iter()
                    .map(|(parameter, vertex)| EdgeSplitVertexPoint {
                        parameter,
                        vertex: EdgeSplitVertex::Existing(vertex),
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let requests = cuts
        .iter()
        .map(|(edge, points)| EdgeSplitRequest {
            edge: *edge,
            points,
        })
        .collect::<Vec<_>>();
    let report = split_brep_edges_with_spacing::<CertifiedLineSpacing>(
        &mut topology,
        &requests,
        &[],
        tolerance,
        EdgeSplitBudget {
            max_input_elements: budget.max_source_elements,
            max_edges: budget.max_source_elements,
            max_points: budget.max_arrangement_half_edges,
            max_new_vertices: budget.max_source_elements,
            max_loop_occurrences: budget.max_source_elements,
            max_pcurves: budget.max_source_elements,
        },
    )
    .map_err(|e| partition_error(LineError::Split(e)))?;
    let mappings = report
        .mappings
        .into_iter()
        .map(|m| (m.source, m.split.edges))
        .collect();
    Ok(Candidate {
        topology,
        vertices,
        mappings,
    })
}
