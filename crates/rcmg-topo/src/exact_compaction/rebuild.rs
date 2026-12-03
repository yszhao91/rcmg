//! 原Solid重建正文供所有显式根复用；不改变native曲线、方向、容差或pcurve。
use super::{ExactCompactionError as Error, ExactCompactionMap, retain::Kept};
use crate::{BRepPCurve, BRepTopology, OrientedEdge};
use alloc::{format, vec};
pub(super) fn apply(
    topology: &BRepTopology,
    keep: &Kept,
) -> Result<(BRepTopology, ExactCompactionMap), Error> {
    let mut rebuilt = BRepTopology::new();
    let mut map = ExactCompactionMap {
        vertices: vec![None; topology.vertices.len()],
        edges: vec![None; topology.edges.len()],
        loops: vec![None; topology.loops.len()],
        faces: vec![None; topology.faces.len()],
        shells: vec![None; topology.shells.len()],
        solids: vec![None; topology.solids.len()],
        pcurves: vec![None; topology.pcurves.len()],
    };

    for (index, vertex) in topology.vertices.iter().enumerate() {
        if keep.vertices[index] {
            let id = rebuilt.add_vertex(vertex.point);
            rebuilt.vertices[id.0].tolerance = vertex.tolerance;
            map.vertices[index] = Some(id);
        }
    }
    for (index, edge) in topology.edges.iter().enumerate() {
        if keep.edges[index] {
            let start = mapped(&map.vertices, edge.start_vertex.0, "边起点")?;
            let end = mapped(&map.vertices, edge.end_vertex.0, "边终点")?;
            let id = rebuilt.add_edge(start, end, edge.curve.clone(), edge.parameter_range);
            rebuilt.edges[id.0].degenerate = edge.degenerate;
            map.edges[index] = Some(id);
        }
    }
    for (index, boundary_loop) in topology.loops.iter().enumerate() {
        if keep.loops[index] {
            let id = rebuilt.add_loop(boundary_loop.is_outer);
            for occurrence in &boundary_loop.edges {
                rebuilt.loops[id.0].add_edge(OrientedEdge {
                    edge_id: mapped(&map.edges, occurrence.edge_id.0, "环边")?,
                    orientation: occurrence.orientation,
                });
            }
            map.loops[index] = Some(id);
        }
    }
    for (index, face) in topology.faces.iter().enumerate() {
        if keep.faces[index] {
            let outer_loop = mapped(&map.loops, face.outer_loop.0, "面外环")?;
            let id = rebuilt.add_face(face.surface.clone(), outer_loop);
            rebuilt.faces[id.0].orientation = face.orientation;
            for loop_id in &face.inner_loops {
                rebuilt.faces[id.0].add_inner_loop(mapped(&map.loops, loop_id.0, "面内环")?);
            }
            map.faces[index] = Some(id);
        }
    }
    for (index, shell) in topology.shells.iter().enumerate() {
        if keep.shells[index] {
            let id = rebuilt.add_shell(shell.closed);
            for face_id in &shell.faces {
                rebuilt.shells[id.0].add_face(mapped(&map.faces, face_id.0, "壳体面")?);
            }
            map.shells[index] = Some(id);
        }
    }
    for (index, solid) in topology.solids.iter().enumerate() {
        if !keep.solids[index] {
            continue;
        }
        let outer_shell = mapped(&map.shells, solid.outer_shell.0, "实体外壳")?;
        let id = rebuilt.add_solid(outer_shell);
        for shell_id in &solid.inner_shells {
            rebuilt.solids[id].add_inner_shell(mapped(&map.shells, shell_id.0, "实体内壳")?);
        }
        map.solids[index] = Some(id);
    }

    for (index, pcurve) in topology.pcurves.iter().enumerate() {
        let (Some(face_id), Some(loop_id), Some(edge_id)) = (
            map.faces[pcurve.face_id.0],
            map.loops[pcurve.loop_id.0],
            map.edges[pcurve.edge_id.0],
        ) else {
            continue;
        };
        map.pcurves[index] = Some(rebuilt.pcurves.len());
        rebuilt.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index: pcurve.edge_index,
            edge_id,
            curve: pcurve.curve.clone(),
            parameter_range: pcurve.parameter_range,
        });
    }
    Ok((rebuilt, map))
}
fn mapped<T: Copy>(
    mapping: &[Option<T>],
    index: usize,
    relation: &'static str,
) -> Result<T, Error> {
    mapping
        .get(index)
        .and_then(|value| *value)
        .ok_or_else(|| Error::InvalidResult(format!("{relation}没有压实映射：{index}")))
}
