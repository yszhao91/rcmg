//! 只读计划先完成全部参数、身份和预算检查，再装配一次出现映射。
use super::{PreparedBatch, add, cuts, limit, remap, vector};
use crate::edge_split::spacing::EdgeSplitSpacingPolicy;
use crate::edge_split::types::*;
use crate::{BRepEdge, BRepTopology, BRepVertex, EdgeId, VertexId};
use rcmg_core::XYZ;

pub(super) fn build<S: EdgeSplitSpacingPolicy>(
    topology: &BRepTopology,
    requests: &[EdgeSplitRequest<'_>],
    new_points: &[XYZ<f32>],
    tolerance: f32,
    budget: EdgeSplitBudget,
) -> Result<PreparedBatch, EdgeSplitBatchError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(EdgeSplitError::InvalidTolerance.into());
    }
    limit(requests.len(), budget.max_edges)?;
    limit(new_points.len(), budget.max_new_vertices)?;
    let count = requests.iter().try_fold(0, |n, r| add(n, r.points.len()))?;
    limit(count, budget.max_points)?;
    limit(input_count(topology)?, budget.max_input_elements)?;
    topology
        .validate()
        .map_err(|_| EdgeSplitError::InvalidTopology)?;
    add(topology.vertices.len(), new_points.len())?;
    add(topology.edges.len(), count)?;
    let mut indices = vector(topology.edges.len())?;
    indices.resize(topology.edges.len(), None);
    let mut used = vector(new_points.len())?;
    used.resize(new_points.len(), false);
    let mut cuts_by_request = vector(requests.len())?;
    for (index, request) in requests.iter().enumerate() {
        let slot = indices
            .get_mut(request.edge.0)
            .ok_or(EdgeSplitError::InvalidEdge)?;
        if slot.replace(index).is_some() {
            return Err(EdgeSplitBatchError::DuplicateEdge);
        }
        cuts_by_request.push(cuts::ordered::<S>(
            topology,
            request.edge,
            request.points,
            new_points,
            &mut used,
            tolerance,
        )?);
    }
    if used.iter().any(|used| !used) {
        return Err(EdgeSplitBatchError::InvalidVertex);
    }
    let mut vertices = vector(new_points.len())?;
    let mut ids = vector(new_points.len())?;
    for (slot, point) in new_points.iter().enumerate() {
        if !cuts::finite(*point) {
            return Err(EdgeSplitBatchError::InvalidVertex);
        }
        let id = VertexId(add(topology.vertices.len(), slot)?);
        vertices.push(BRepVertex::new(id, *point).with_tolerance(tolerance));
        ids.push(id);
    }
    let mut mappings = vector(requests.len())?;
    let mut replacements = vector(requests.len())?;
    let mut edges = vector(count)?;
    for (request, cuts) in requests.iter().zip(cuts_by_request) {
        let source = &topology.edges[request.edge.0];
        let mut child_ids = vector(add(cuts.len(), 1)?)?;
        let mut child_vertices = vector(cuts.len())?;
        child_ids.push(request.edge);
        replacements.push(cuts.first().map(|first| {
            let mut head = source.clone();
            head.end_vertex = first.vertex;
            head.parameter_range.1 = first.parameter;
            head.degenerate = head.start_vertex == head.end_vertex;
            (request.edge.0, head)
        }));
        for (index, cut) in cuts.iter().enumerate() {
            let id = EdgeId(add(topology.edges.len(), edges.len())?);
            let end = cuts
                .get(index + 1)
                .map(|c| c.vertex)
                .unwrap_or(source.end_vertex);
            let parameter = cuts
                .get(index + 1)
                .map(|c| c.parameter)
                .unwrap_or(source.parameter_range.1);
            edges.push(BRepEdge::new(
                id,
                cut.vertex,
                end,
                source.curve.clone(),
                (cut.parameter, parameter),
            ));
            child_ids.push(id);
            child_vertices.push(cut.vertex);
        }
        mappings.push(EdgeSplitMapping {
            source: request.edge,
            split: EdgeSplitResult {
                edges: child_ids,
                vertices: child_vertices,
            },
        });
    }
    let (loops, pcurves) =
        remap::build(topology, &indices, &mappings, &replacements, &edges, budget)?;
    Ok(PreparedBatch {
        replacements,
        edges,
        vertices,
        loops,
        pcurves,
        result: EdgeSplitBatchResult {
            mappings,
            new_vertices: ids,
        },
    })
}

fn input_count(topology: &BRepTopology) -> Result<usize, EdgeSplitBatchError> {
    let mut count = 0;
    for length in [
        topology.vertices.len(),
        topology.edges.len(),
        topology.loops.len(),
        topology.faces.len(),
        topology.shells.len(),
        topology.solids.len(),
        topology.pcurves.len(),
    ] {
        count = add(count, length)?;
    }
    for item in &topology.loops {
        count = add(count, item.edges.len())?;
    }
    for item in &topology.faces {
        count = add(count, item.inner_loops.len())?;
    }
    for item in &topology.shells {
        count = add(count, item.faces.len())?;
    }
    for item in &topology.solids {
        count = add(count, item.inner_shells.len())?;
    }
    Ok(count)
}
