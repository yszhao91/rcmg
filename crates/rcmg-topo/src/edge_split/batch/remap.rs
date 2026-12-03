//! 每个原环统一装配，每个原pcurve统一映射；不按切边数量重扫整表。
use super::{add, limit, vector};
use crate::edge_split::types::*;
use crate::{BRepEdge, BRepPCurve, BRepTopology, EdgeOrientation, OrientedEdge};
use alloc::vec::Vec;
use core::ops::Range;

type LoopReplacement = (usize, Vec<OrientedEdge>);
type Remapped = (Vec<LoopReplacement>, Option<Vec<BRepPCurve>>);
type LoopMap = Option<(usize, Vec<Range<usize>>)>;

pub(super) fn build(
    topology: &BRepTopology,
    indices: &[Option<usize>],
    mappings: &[EdgeSplitMapping],
    replacements: &[Option<(usize, BRepEdge)>],
    added: &[BRepEdge],
    budget: EdgeSplitBudget,
) -> Result<Remapped, EdgeSplitBatchError> {
    let mut loops = vector(topology.loops.len())?;
    let mut ranges: Vec<LoopMap> = vector(topology.loops.len())?;
    let mut occurrence_count = 0;
    for (loop_index, item) in topology.loops.iter().enumerate() {
        let length = item.edges.iter().try_fold(0, |n, e| {
            add(
                n,
                indices[e.edge_id.0]
                    .map(|i| mappings[i].split.edges.len())
                    .unwrap_or(1),
            )
        })?;
        occurrence_count = add(occurrence_count, length)?;
        limit(occurrence_count, budget.max_loop_occurrences)?;
        if length == item.edges.len() {
            ranges.push(None);
            continue;
        }
        let mut edges = vector(length)?;
        let mut map = vector(item.edges.len())?;
        for occurrence in &item.edges {
            let start = edges.len();
            if let Some(index) = indices[occurrence.edge_id.0] {
                let children = &mappings[index].split.edges;
                match occurrence.orientation {
                    EdgeOrientation::Forward => {
                        edges.extend(children.iter().map(|e| OrientedEdge::forward(*e)))
                    }
                    EdgeOrientation::Reversed => {
                        edges.extend(children.iter().rev().map(|e| OrientedEdge::reversed(*e)))
                    }
                }
            } else {
                edges.push(*occurrence);
            }
            map.push(start..edges.len());
        }
        ranges.push(Some((loops.len(), map)));
        loops.push((loop_index, edges));
    }
    let mut pcurve_count = 0;
    for p in &topology.pcurves {
        let count = ranges[p.loop_id.0]
            .as_ref()
            .map(|(_, map)| map[p.edge_index].len())
            .unwrap_or(1);
        pcurve_count = add(pcurve_count, count)?;
    }
    limit(pcurve_count, budget.max_pcurves)?;
    if loops.is_empty() || topology.pcurves.is_empty() {
        return Ok((loops, None));
    }
    let mut pcurves = vector(pcurve_count)?;
    for original in &topology.pcurves {
        let Some((loop_at, map)) = &ranges[original.loop_id.0] else {
            pcurves.push(original.clone());
            continue;
        };
        for index in map[original.edge_index].clone() {
            let edge_id = loops[*loop_at].1[index].edge_id;
            let edge = if edge_id.0 >= topology.edges.len() {
                &added[edge_id.0 - topology.edges.len()]
            } else if let Some(at) = indices[edge_id.0] {
                replacements[at]
                    .as_ref()
                    .map(|(_, edge)| edge)
                    .unwrap_or(&topology.edges[edge_id.0])
            } else {
                &topology.edges[edge_id.0]
            };
            let mut mapped = original.clone();
            mapped.edge_index = index;
            mapped.edge_id = edge_id;
            mapped.parameter_range = edge.parameter_range;
            pcurves.push(mapped);
        }
    }
    Ok((loops, Some(pcurves)))
}
