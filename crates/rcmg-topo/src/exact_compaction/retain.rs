//! 显式根子集的固定维度闭包；一次逐层扫描，不逐根重复DFS。
use super::ExactCompactionError as Error;
use crate::{BRepTopology, ExactTopologyEntity};
use alloc::{collections::BTreeSet, format, vec, vec::Vec};
pub(super) struct Kept {
    pub vertices: Vec<bool>,
    pub edges: Vec<bool>,
    pub loops: Vec<bool>,
    pub faces: Vec<bool>,
    pub shells: Vec<bool>,
    pub solids: Vec<bool>,
}
pub(super) fn from_roots(
    topology: &BRepTopology,
    roots: &[ExactTopologyEntity],
    from_seeds: bool,
) -> Result<Kept, Error> {
    use ExactTopologyEntity as E;
    let mut keep = Kept {
        vertices: vec![false; topology.vertices.len()],
        edges: vec![false; topology.edges.len()],
        loops: vec![false; topology.loops.len()],
        faces: vec![false; topology.faces.len()],
        shells: vec![false; topology.shells.len()],
        solids: vec![false; topology.solids.len()],
    };
    let mut seen = BTreeSet::new();
    for &root in roots {
        let (kind, index, table) = match root {
            E::Vertex(id) => (0, id.0, &mut keep.vertices),
            E::Edge(id) => (1, id.0, &mut keep.edges),
            E::Loop(id) => (2, id.0, &mut keep.loops),
            E::Face(id) => (3, id.0, &mut keep.faces),
            E::Shell(id) => (4, id.0, &mut keep.shells),
            E::Solid(id) => (5, id, &mut keep.solids),
            _ => return Err(Error::InvalidRoots(format!("不支持顶层根 {root:?}"))),
        };
        if !seen.insert((kind, index)) && !from_seeds {
            return Err(Error::InvalidRoots(format!("重复根 {root:?}")));
        }
        mark(table, index, "显式根")?;
    }
    for (at, solid) in topology.solids.iter().enumerate() {
        if keep.solids[at] {
            mark(&mut keep.shells, solid.outer_shell.0, "实体外壳")?;
            for id in &solid.inner_shells {
                mark(&mut keep.shells, id.0, "实体内壳")?;
            }
        }
    }
    for (index, shell) in topology.shells.iter().enumerate() {
        if keep.shells[index] {
            for face_id in &shell.faces {
                mark(&mut keep.faces, face_id.0, "壳体面")?;
            }
        }
    }
    for (index, face) in topology.faces.iter().enumerate() {
        if keep.faces[index] {
            mark(&mut keep.loops, face.outer_loop.0, "面外环")?;
            for loop_id in &face.inner_loops {
                mark(&mut keep.loops, loop_id.0, "面内环")?;
            }
        }
    }
    for (index, boundary_loop) in topology.loops.iter().enumerate() {
        if keep.loops[index] {
            for occurrence in &boundary_loop.edges {
                mark(&mut keep.edges, occurrence.edge_id.0, "环边")?;
            }
        }
    }
    for (index, edge) in topology.edges.iter().enumerate() {
        if keep.edges[index] {
            mark(&mut keep.vertices, edge.start_vertex.0, "边起点")?;
            mark(&mut keep.vertices, edge.end_vertex.0, "边终点")?;
        }
    }

    Ok(keep)
}
fn mark(retained: &mut [bool], index: usize, relation: &str) -> Result<(), Error> {
    let slot = retained
        .get_mut(index)
        .ok_or_else(|| Error::InvalidSource(format!("{relation}引用越界：{index}")))?;
    *slot = true;
    Ok(())
}
