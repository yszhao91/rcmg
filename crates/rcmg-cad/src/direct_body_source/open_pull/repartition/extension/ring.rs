//! 同一候选的真实EdgeUse拼环与纵边替换；拓扑后继只有公共join实现。
use super::*;
use rcmg_topo::{
    PlanarBRepRegion, PlanarBRepRegionAssembly, PlanarBRepRegionFrame,
    assemble_planar_brep_regions_with_frames_in_place, join_brep_outer_edge_uses,
};

pub(super) fn assemble(
    candidate: &mut split::Candidate,
    r: &Request<'_>,
    extension: &Extension,
    pair: &Pair,
    replacements: &BTreeMap<EdgeId, EdgeId>,
) -> Result<PlanarBRepRegionAssembly, Error> {
    let t = &mut candidate.topology;
    let old = &r.decoded.topology.faces[pair.old.0];
    let SurfaceGeometry::Plane(plane) = old.surface else {
        return Err(Error::UnsupportedGeometry("延长原壁非Plane"));
    };
    let original = r.decoded.topology.loops[old.outer_loop.0].edges.clone();
    let tool = &r.extruded.topology;
    let f = &tool.faces[pair.tool.0];
    let offset = r.decoded.topology.edges.len();
    let seam = &t.edges[pair.seam.0];
    let base = &tool.edges[pair.base.0];
    let base_pair = [
        candidate.vertices[base.start_vertex.0],
        candidate.vertices[base.end_vertex.0],
    ];
    let base_reversed = if base_pair == [seam.start_vertex, seam.end_vertex] {
        false
    } else if base_pair == [seam.end_vertex, seam.start_vertex] {
        true
    } else {
        return Err(Error::InvalidTopology("延长base Edge没有同一typed端点"));
    };
    let mut strip = tool.loops[f.outer_loop.0]
        .edges
        .iter()
        .map(|u| OrientedEdge {
            edge_id: if u.edge_id == pair.base {
                pair.seam
            } else {
                EdgeId(offset + u.edge_id.0)
            },
            orientation: if u.edge_id == pair.base && base_reversed {
                reverse(u.orientation)
            } else {
                u.orientation
            },
        })
        .collect::<Vec<_>>();
    if extension.plan.patch.face(f.orientation) != old.orientation {
        strip.reverse();
        for u in &mut strip {
            u.orientation = reverse(u.orientation);
        }
    }
    let ring = join_brep_outer_edge_uses(
        t,
        &original,
        &strip,
        pair.seam,
        Budget::default().max_source_elements,
    )
    .map_err(|_| Error::OpenShellPullUnsupported("延长壁没有唯一简单frontier拼环"))?;
    let ring = collapse(t, &ring, replacements)?;
    if ring.len() != 4 {
        return Err(Error::InvalidTopology("完整quad延长未得到四边外环"));
    }
    let region = PlanarBRepRegion {
        outer: ring
            .iter()
            .map(|u| {
                regions::from_edge(
                    t,
                    pair.old,
                    u.edge_id,
                    u.orientation == EdgeOrientation::Forward,
                    plane,
                    r.source.tolerance,
                )
            })
            .collect::<Result<_, _>>()?,
        inner: Vec::new(),
    };
    assemble_planar_brep_regions_with_frames_in_place(
        t,
        &[pair.old],
        &[region],
        &[PlanarBRepRegionFrame {
            plane,
            orientation: old.orientation,
        }],
        Budget::default().max_source_elements,
        r.source.tolerance,
    )
    .map_err(|e| partition_error(LineError::RegionAssembly(e)))
}
fn reverse(o: EdgeOrientation) -> EdgeOrientation {
    if o == EdgeOrientation::Forward {
        EdgeOrientation::Reversed
    } else {
        EdgeOrientation::Forward
    }
}
fn ends(t: &BRepTopology, u: OrientedEdge) -> [VertexId; 2] {
    let e = &t.edges[u.edge_id.0];
    if u.orientation == EdgeOrientation::Forward {
        [e.start_vertex, e.end_vertex]
    } else {
        [e.end_vertex, e.start_vertex]
    }
}
fn collapse(
    t: &BRepTopology,
    ring: &[OrientedEdge],
    replace: &BTreeMap<EdgeId, EdgeId>,
) -> Result<Vec<OrientedEdge>, Error> {
    let mut result = Vec::new();
    let mut used = BTreeSet::new();
    // 相邻两段必须由同一个typed旧纵边映射到同一个新Edge；不按共线/近坐标自动删其它点。
    for (at, &u) in ring.iter().enumerate() {
        let Some(&id) = replace.get(&u.edge_id) else {
            result.push(u);
            continue;
        };
        if !used.insert(id) {
            continue;
        }
        let next = ring[(at + 1) % ring.len()];
        let previous = ring[(at + ring.len() - 1) % ring.len()];
        let [start, end] = if replace.get(&next.edge_id) == Some(&id) {
            [ends(t, u)[0], ends(t, next)[1]]
        } else if replace.get(&previous.edge_id) == Some(&id) {
            [ends(t, previous)[0], ends(t, u)[1]]
        } else {
            return Err(Error::InvalidTopology("纵边两片在外环不相邻"));
        };
        let e = &t.edges[id.0];
        let orientation = if [start, end] == [e.start_vertex, e.end_vertex] {
            EdgeOrientation::Forward
        } else if [start, end] == [e.end_vertex, e.start_vertex] {
            EdgeOrientation::Reversed
        } else {
            return Err(Error::InvalidTopology("纵边替换端口不闭合"));
        };
        result.push(OrientedEdge {
            edge_id: id,
            orientation,
        });
    }
    for at in 0..result.len() {
        if ends(t, result[at])[1] != ends(t, result[(at + 1) % result.len()])[0] {
            return Err(Error::InvalidTopology("延长外环端口断开"));
        }
    }
    Ok(result)
}
