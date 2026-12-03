//! 仅本笔完整圆cap-ring/唯一旧侧Face的准入；原用户分割、其它root或未知trim不规整。
use super::*;
use crate::direct_body_source::DirectBodyLineBudget;
use alloc::format;
use rcmg_topo::{CurveGeometry, EdgeId, EdgeOrientation, PCurveDomainOptions};

pub(super) fn prepare(
    result: &ExactBrepBooleanResult,
    r: &Request<'_>,
) -> Result<Option<Plan>, Error> {
    if r.distance <= 0.
        || !r.prepared.region.holes.is_empty()
        || crate::exact_extrude::periodic::certify(&r.prepared.region.outer.edges).is_none()
    {
        return Ok(None);
    }
    let face = &r.target.faces[r.selected.0];
    if !face.inner_loops.is_empty() {
        return Ok(None);
    }
    let cap = &r.target.loops[face.outer_loop.0].edges;
    for row in cap {
        let edge = &r.target.edges[row.edge_id.0];
        if [edge.start_vertex, edge.end_vertex]
            .into_iter()
            .any(|id| r.protected.contains(&r.source.vertices[id.0].id))
        {
            return Ok(None);
        }
    }
    let cap_ids = cap.iter().map(|row| row.edge_id).collect::<BTreeSet<_>>();
    let mut adjacent = BTreeMap::<EdgeId, BTreeSet<FaceId>>::new();
    // 完整旧scope只扫描一次；不对每条cap边重复遍历所有Face/Loop。
    for other in &r.target.faces {
        if other.id == r.selected {
            continue;
        }
        for l in core::iter::once(other.outer_loop).chain(other.inner_loops.iter().copied()) {
            for row in &r.target.loops[l.0].edges {
                if cap_ids.contains(&row.edge_id) {
                    adjacent.entry(row.edge_id).or_default().insert(other.id);
                }
            }
        }
    }
    let mut old_side = None;
    for boundary in cap {
        let Some(neighbours) = adjacent.get(&boundary.edge_id) else {
            return Ok(None);
        };
        if neighbours.len() != 1 {
            return Ok(None);
        }
        let side = *neighbours.first().expect("已核唯一原owner");
        if old_side.is_some_and(|old| old != side) {
            return Ok(None);
        }
        old_side = Some(side);
    }
    let Some(old_side) = old_side else {
        return Ok(None);
    };
    let sides = r
        .tool
        .edges
        .iter()
        .map(|row| row.side_face)
        .collect::<BTreeSet<_>>();
    let sides = sides.into_iter().collect::<Vec<_>>();
    let [tool_side] = sides.as_slice() else {
        return Ok(None);
    };
    let find = |source: ExactBrepFaceSource| -> Option<FaceId> {
        let found = result
            .face_sources
            .iter()
            .enumerate()
            .filter(|(_, sources)| sources.as_slice() == [source])
            .map(|(i, _)| FaceId(i))
            .collect::<Vec<_>>();
        let [face] = found.as_slice() else {
            return None;
        };
        Some(*face)
    };
    let Some(keep) = find(ExactBrepFaceSource {
        operand: BooleanOperandSide::Target,
        face: old_side,
    }) else {
        return Ok(None);
    };
    let Some(retire) = find(ExactBrepFaceSource {
        operand: BooleanOperandSide::Tool,
        face: *tool_side,
    }) else {
        return Ok(None);
    };
    let t = &result.topology;
    let (a, b) = (&t.faces[keep.0], &t.faces[retire.0]);
    let Some(forward) = support::same_support(&a.surface, &b.surface) else {
        return Ok(None);
    };
    if (a.orientation == b.orientation) != forward {
        return Ok(None);
    }
    for face in [keep, retire] {
        if !rectangular(t, face)? {
            return Ok(None);
        }
    }
    let first = &t.loops[a.outer_loop.0].edges;
    let other = t.loops[b.outer_loop.0]
        .edges
        .iter()
        .map(|row| row.edge_id)
        .collect::<BTreeSet<_>>();
    let shared = first
        .iter()
        .filter(|row| other.contains(&row.edge_id))
        .map(|row| row.edge_id)
        .collect::<BTreeSet<_>>();
    if !complete_ring(t, first, &shared) {
        return Ok(None);
    }
    let mut rings = match rcmg_topo::splice_brep_selected_face_boundaries(
        t,
        &[keep, retire],
        &shared,
        DirectBodyLineBudget::default().max_source_elements,
    ) {
        Ok(rings) => rings,
        Err(rcmg_topo::OuterBoundaryJoinError::Budget) => return Ok(None),
        Err(_) => {
            return Err(Error::InvalidTopology(
                "周期完整frontier不能由原拓扑行走拼接",
            ));
        }
    };
    if rings.len() != 1 {
        return Err(Error::InvalidTopology("周期完整frontier合域不是单一参数环"));
    }
    let occurrences = rings.pop().expect("已核唯一环");
    let mut pcurves = Vec::with_capacity(occurrences.len());
    for &row in &occurrences {
        let Some(mapped) = parameters::mapped(t, keep, row, r.source.tolerance)? else {
            return Ok(None);
        };
        pcurves.push(mapped);
    }
    Ok(Some(Plan {
        keep,
        retire,
        old_side: old_side.0,
        occurrences,
        pcurves,
    }))
}
fn rectangular(t: &BRepTopology, face: FaceId) -> Result<bool, Error> {
    let f = &t.faces[face.0];
    if !f.inner_loops.is_empty() {
        return Ok(false);
    }
    for (index, _) in t.loops[f.outer_loop.0].edges.iter().enumerate() {
        if !matches!(
            t.pcurve(face, f.outer_loop, index).map(|p| &p.curve),
            Some(rcmg_topo::ParametricCurve2D::Line { .. })
        ) {
            return Ok(false);
        }
    }
    let domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        t,
        face,
        PCurveDomainOptions::default(),
    )
    .map_err(|_| Error::InvalidTopology("周期侧Face原参数域无效"))?;
    let Some((u, _)) = domain.exact_axis_aligned_rectangle() else {
        return Ok(false);
    };
    Ok(u == (0., core::f32::consts::TAU))
}
fn complete_ring(
    t: &BRepTopology,
    ring: &[rcmg_topo::OrientedEdge],
    selected: &BTreeSet<EdgeId>,
) -> bool {
    if selected.len() < 2 {
        return false;
    }
    let mut edges = ring
        .iter()
        .filter(|row| selected.contains(&row.edge_id))
        .map(|row| {
            let edge = &t.edges[row.edge_id.0];
            let (a, b) = if row.orientation == EdgeOrientation::Forward {
                (edge.start_vertex, edge.end_vertex)
            } else {
                (edge.end_vertex, edge.start_vertex)
            };
            crate::ExactProfileEdge {
                source_name: format!("boundary/{}", row.edge_id.0),
                start: t.vertices[a.0].point,
                end: t.vertices[b.0].point,
                curve: edge.curve.clone(),
                parameter_range: if row.orientation == EdgeOrientation::Forward {
                    edge.parameter_range
                } else {
                    (edge.parameter_range.1, edge.parameter_range.0)
                },
            }
        })
        .collect::<Vec<_>>();
    if edges.len() != selected.len()
        || edges
            .iter()
            .any(|e| !matches!(e.curve, CurveGeometry::CircularArc { .. }))
    {
        return false;
    }
    let increasing = edges[0].parameter_range.1 > edges[0].parameter_range.0;
    let start = if increasing {
        0.
    } else {
        core::f32::consts::TAU
    };
    let Some(at) = edges.iter().position(|e| e.parameter_range.0 == start) else {
        return false;
    };
    edges.rotate_left(at);
    crate::exact_extrude::periodic::certify(&edges).is_some()
}
