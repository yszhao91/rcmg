//! 业务影响闭包只消费同Topo组件及完整Face环谱系；不再求交/DFS/按坐标拼图。
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};
use rcmg_topo::planar_arrangement::{PlanarArrangement, PlanarRegionBoundary};

pub(super) fn select<'a>(
    scope: &Catalog,
    graph: &PlanarArrangement<usize>,
    components: impl Iterator<Item = &'a BTreeSet<usize>>,
    boundaries: &[PlanarRegionBoundary],
    owners: &[Option<FaceId>],
    changes: audit::Changes,
    budget: Budget,
) -> Result<(BTreeSet<usize>, BTreeSet<FaceId>), Error> {
    let pending = scope.decoded.topology.edges.len();
    let mut faces = changes.faces;
    if boundaries.len() != owners.len() {
        return Err(Error::UncertifiedJunction);
    }
    let components = components
        .map(|row| row.iter().copied().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut by_source = BTreeMap::new();
    for (at, component) in components.iter().enumerate() {
        for &source in component {
            if by_source.insert(source, at).is_some() {
                return Err(Error::UncertifiedJunction);
            }
        }
    }
    let mut incident = BTreeMap::<usize, Vec<FaceId>>::new();
    let mut face_edges = BTreeMap::<FaceId, BTreeSet<usize>>::new();
    let t = &scope.decoded.topology;
    for &face in &scope.faces {
        let f = &t.faces[face.0];
        let rows = core::iter::once(f.outer_loop)
            .chain(f.inner_loops.iter().copied())
            .flat_map(|ring| t.loops[ring.0].edges.iter().map(|edge| edge.edge_id.0))
            .collect::<BTreeSet<_>>();
        for &source in &rows {
            incident.entry(source).or_default().push(face);
        }
        face_edges.insert(face, rows);
    }
    let mut queue = alloc::vec![pending];
    queue.extend(changes.sources);
    let mut count = BTreeMap::<FaceId, usize>::new();
    for (boundary, &owner) in boundaries.iter().zip(owners) {
        if let Some(face) = owner {
            *count.entry(face).or_default() += 1;
        }
        let mut touched = false;
        for &half in &boundary.outer {
            touched |= junctions::pending_only(graph, half, pending)?;
        }
        if touched {
            // 真正新外环围入的全部old holes/islands，由原净区域算法给出，不能只查笔画AABB。
            for &half in boundary.outer.iter().chain(boundary.inner.iter().flatten()) {
                queue.extend(
                    graph
                        .atom_sources(half)
                        .ok_or(Error::UncertifiedJunction)?
                        .map(|row| *row.source_id),
                );
            }
        }
    }
    for &face in &scope.faces {
        if count.get(&face).copied() != Some(1) {
            faces.insert(face);
        }
    }
    for face in &faces {
        queue.extend(face_edges.get(face).ok_or(Error::UncertifiedJunction)?);
    }
    let mut selected = BTreeSet::new();
    let mut expanded_components = BTreeSet::new();
    while let Some(source) = queue.pop() {
        if !selected.insert(source) {
            continue;
        }
        if selected.len() > budget.max_plane_edges {
            return Err(Error::Budget);
        }
        let component = *by_source.get(&source).ok_or(Error::UncertifiedJunction)?;
        if expanded_components.insert(component) {
            queue.extend(&components[component]);
        }
        for &face in incident.get(&source).into_iter().flatten() {
            if faces.insert(face) {
                queue.extend(&face_edges[&face]);
            }
        }
    }
    // pending不属于旧存储；保持全源稳定槽，不把K重新编号为局部序号。
    if !selected.remove(&pending) {
        return Err(Error::UncertifiedJunction);
    }
    Ok((selected, faces))
}
