//! 真实frontier与全所有权准入；不按ID前缀/近点判断历史自动线。
use super::*;
use rcmg_topo::ExactTopologyEntity;

pub(super) fn prepare(
    r: &Request<'_>,
    context: &super::super::super::eligibility::Context<'_>,
    distance: f32,
) -> Result<Option<Extension>, Error> {
    let t = &r.decoded.topology;
    let target = &t.faces[r.selected.0];
    if !target.inner_loops.is_empty() || r.extruded.regions.len() != 1 {
        return Ok(None);
    }
    let data = project::Inputs::new(r.decoded, r.prepared, r.extruded)?;
    let mut pairs = Vec::new();
    let mut owners = BTreeSet::new();
    let mut frontier = BTreeSet::new();
    for row in &r.extruded.edges {
        let Some(at) = r.decoded.index.get(&row.source_name) else {
            return Ok(None);
        };
        if at.kind != DirectBodyElementKind::Edge {
            return Ok(None);
        }
        let seam = EdgeId(at.index);
        let uses = face_owners(t, seam);
        let [a, b] = uses.as_slice() else {
            return Ok(None);
        };
        let old = if *a == r.selected {
            *b
        } else if *b == r.selected {
            *a
        } else {
            return Ok(None);
        };
        let wall = &t.faces[old.0];
        if !wall.inner_loops.is_empty()
            || t.loops[wall.outer_loop.0].edges.len() != 4
            || !owners.insert(old)
        {
            return Ok(None);
        }
        let SurfaceGeometry::Plane(old_plane) = wall.surface else {
            return Ok(None);
        };
        let SurfaceGeometry::Plane(new_plane) = data.tool.faces[row.side_face.0].surface else {
            return Ok(None);
        };
        if project::same_plane(old_plane, new_plane)?.is_none() {
            return Ok(None);
        }
        let e = &t.edges[seam.0];
        frontier.extend([e.start_vertex, e.end_vertex]);
        pairs.push(Pair {
            old,
            tool: row.side_face,
            seam,
            base: row.base_edge,
        });
    }
    if pairs.len() != r.extruded.edges.len() || frontier.len() != pairs.len() {
        return Ok(None);
    }
    // 显式root及其它工作根共享点不属于本笔可退役frontier。
    if r.protected.iter().any(|id| {
        r.decoded.index.get(id).is_some_and(|p| {
            p.kind == DirectBodyElementKind::Vertex && frontier.contains(&VertexId(p.index))
        })
    }) || r.decoded.roots.iter().any(|root| match root {
        ExactTopologyEntity::Vertex(v) => frontier.contains(v),
        ExactTopologyEntity::Edge(e) => pairs.iter().any(|p| p.seam == *e),
        _ => false,
    }) {
        return Ok(None);
    }
    let mut longitudinal = Vec::new();
    for row in &r.extruded.edges {
        let Some(vertical) = row.vertical_start_edge else {
            return Ok(None);
        };
        let Some(&base) = data.base.get(&row.base_start_vertex) else {
            return Ok(None);
        };
        let incident = t
            .edges
            .iter()
            .filter(|e| e.start_vertex == base || e.end_vertex == base)
            .map(|e| e.id)
            .collect::<Vec<_>>();
        // 两条本笔cap边+一条旧纵边；任何用户线、分岔或额外owner都不自动清理。
        if incident.len() != 3 {
            return Ok(None);
        }
        let rest = incident
            .iter()
            .copied()
            .filter(|e| !pairs.iter().any(|p| p.seam == *e))
            .collect::<Vec<_>>();
        let [old] = rest.as_slice() else {
            return Ok(None);
        };
        let wall_owners = face_owners(t, *old);
        if wall_owners.len() != 2 || wall_owners.iter().any(|id| !owners.contains(id)) {
            return Ok(None);
        }
        // 纵边属于两壁，但求交横边row.top_edge只属于此row.side_face。
        // 必须沿真实Extrude/Pair来源选Frame，不能按FaceId排序挑邻壁。
        let pair = pairs
            .iter()
            .find(|pair| pair.tool == row.side_face)
            .ok_or(Error::InvalidTopology("纵边缺本笔side Face来源"))?;
        if !wall_owners.contains(&pair.old) {
            return Err(Error::InvalidTopology("纵边不属于本笔side Face"));
        }
        let SurfaceGeometry::Plane(plane) = t.faces[pair.old.0].surface else {
            return Ok(None);
        };
        let Some(parameter) = carrier::parameter(r, &data, *old, row, plane)? else {
            return Ok(None);
        };
        longitudinal.push(Longitudinal {
            old: *old,
            tool: vertical,
            base,
            top: row.top_start_vertex,
            parameter,
        });
    }
    let plan::Analysis {
        mut plan,
        uncovered,
        any_cancelled,
    } = plan::analyze(
        r.decoded,
        r.prepared,
        r.extruded,
        r.selected,
        r.source.tolerance,
        context,
        distance,
    )?;
    if uncovered || any_cancelled || plan.groups.len() != pairs.len() {
        return Ok(None);
    }
    for group in &plan.groups {
        if group.old.len() != 1
            || group.cuts.values().any(|v| !v.is_empty())
            || group.cells.retained.len() != 2
        {
            return Ok(None);
        }
        let Some(pair) = pairs.iter().find(|p| group.old == [p.old]) else {
            return Ok(None);
        };
        let old = group
            .cells
            .retained
            .iter()
            .find(|c| c.origin == coverage::Origin::Existing && c.source == pair.old);
        let new = group
            .cells
            .retained
            .iter()
            .find(|c| c.origin == coverage::Origin::Swept && c.source == pair.tool);
        let (Some(a), Some(b)) = (old, new) else {
            return Ok(None);
        };
        if a.sense != b.sense
            || !group.boundaries[a.region].inner.is_empty()
            || !group.boundaries[b.region].inner.is_empty()
        {
            return Ok(None);
        }
    }
    plan.affected = owners;
    Ok(Some(Extension {
        plan,
        pairs,
        longitudinal,
    }))
}
fn face_owners(t: &BRepTopology, edge: EdgeId) -> Vec<FaceId> {
    t.faces
        .iter()
        .filter(|f| {
            core::iter::once(f.outer_loop)
                .chain(f.inner_loops.iter().copied())
                .any(|id| t.loops[id.0].edges.iter().any(|e| e.edge_id == edge))
        })
        .map(|f| f.id)
        .collect()
}
