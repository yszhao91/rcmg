//! CAD原Loop到中性wall/半边材料侧种子；不复制分类、图连通或材料传播算法。
use super::line::DirectBodyLineError as Error;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, VertexId};
use rcmg_topo::{EdgeOrientation, LoopId, planar_arrangement::PlanarArrangement};

pub(super) struct Projection {
    // 同一source可被相邻原Face以相反材料侧使用，不能按坐标或Face sense去重。
    sources: BTreeMap<usize, Vec<(FaceId, bool)>>,
}
impl Projection {
    /// 返回的outer符号仅供原native Frame/sense发布；不作为新有理微面面积报告。
    pub fn new(
        t: &BRepTopology,
        faces: &[FaceId],
        max_entries: usize,
        edge_source: impl Fn(EdgeId) -> Result<usize, Error>,
        vertex_uv: impl Fn(VertexId) -> Result<[f32; 2], Error>,
    ) -> Result<(Self, Vec<bool>), Error> {
        let count = faces.iter().try_fold(faces.len(), |n, face| {
            let f = &t.faces[face.0];
            core::iter::once(f.outer_loop)
                .chain(f.inner_loops.iter().copied())
                .try_fold(n, |n, id| {
                    n.checked_add(t.loops[id.0].edges.len())
                        .ok_or(Error::Budget)
                })
        })?;
        if count > max_entries {
            return Err(Error::Budget);
        }
        let mut sources = BTreeMap::<usize, Vec<(FaceId, bool)>>::new();
        let mut signs = Vec::with_capacity(faces.len());
        for &face in faces {
            let f = &t.faces[face.0];
            for (at, id) in core::iter::once(f.outer_loop)
                .chain(f.inner_loops.iter().copied())
                .enumerate()
            {
                let ccw = ring_ccw(t, id, &edge_source, &vertex_uv)?;
                if at == 0 {
                    signs.push(ccw);
                }
                // 外环材料在内侧、孔环材料在外侧；Face.reversed只影响原发布sense。
                let left_of_loop = ccw ^ (at != 0);
                for edge in &t.loops[id.0].edges {
                    let left_of_source =
                        left_of_loop ^ (edge.orientation == EdgeOrientation::Reversed);
                    sources
                        .entry(edge_source(edge.edge_id)?)
                        .or_default()
                        .push((face, left_of_source));
                }
            }
        }
        Ok((Self { sources }, signs))
    }
    pub fn seeds(
        &self,
        graph: &PlanarArrangement<usize>,
        max_entries: usize,
    ) -> Result<WallSeeds, Error> {
        let mut seed_count = 0usize;
        let mut walls = BTreeSet::new();
        for (at, _) in graph
            .half_edges
            .iter()
            .enumerate()
            .filter(|(at, h)| *at < h.twin)
        {
            for span in graph.atom_sources(at).ok_or(Error::UncertifiedJunction)? {
                if let Some(rows) = self.sources.get(span.source_id) {
                    walls.insert(*span.source_id);
                    seed_count = seed_count.checked_add(rows.len()).ok_or(Error::Budget)?;
                }
            }
        }
        if seed_count.checked_add(walls.len()).ok_or(Error::Budget)? > max_entries {
            return Err(Error::Budget);
        }
        let mut seeds = Vec::with_capacity(seed_count);
        for (at, h) in graph
            .half_edges
            .iter()
            .enumerate()
            .filter(|(at, h)| *at < h.twin)
        {
            for span in graph.atom_sources(at).ok_or(Error::UncertifiedJunction)? {
                if let Some(rows) = self.sources.get(span.source_id) {
                    if !span.parameter_start.is_finite()
                        || !span.parameter_end.is_finite()
                        || span.parameter_start == span.parameter_end
                    {
                        return Err(Error::UncertifiedJunction);
                    }
                    // 方向属于该source出现，不能由代表source代替所有来源的材料侧。
                    for &(owner, left) in rows {
                        let half = if left == (span.parameter_start < span.parameter_end) {
                            at
                        } else {
                            h.twin
                        };
                        seeds.push((half, owner));
                    }
                }
            }
        }
        Ok(WallSeeds { walls, seeds })
    }
    pub fn owners(
        &self,
        graph: &PlanarArrangement<usize>,
        max_entries: usize,
    ) -> Result<Vec<Option<FaceId>>, Error> {
        let WallSeeds { walls, seeds } = self.seeds(graph, max_entries)?;
        // 公共Owner只接中性来源/FaceId；未标记分量仍为void，不借最近点补owner。
        rcmg_topo::planar_arrangement::label_planar_face_owners(graph, &walls, &seeds, max_entries)
            .map_err(owner_error)
    }
}
pub(super) struct WallSeeds {
    pub walls: BTreeSet<usize>,
    pub seeds: Vec<(usize, FaceId)>,
}
fn ring_ccw(
    t: &BRepTopology,
    id: LoopId,
    edge_source: &impl Fn(EdgeId) -> Result<usize, Error>,
    vertex_uv: &impl Fn(VertexId) -> Result<[f32; 2], Error>,
) -> Result<bool, Error> {
    let ring = &t.loops[id.0].edges;
    if ring.is_empty() {
        return Err(Error::RegionClassification(
            "labels.empty_loop: 原Face环没有边",
        ));
    }
    let vertices = |use_: &rcmg_topo::OrientedEdge| {
        let e = &t.edges[use_.edge_id.0];
        if use_.orientation == EdgeOrientation::Forward {
            [e.start_vertex, e.end_vertex]
        } else {
            [e.end_vertex, e.start_vertex]
        }
    };
    let mut segments = Vec::with_capacity(ring.len());
    for (at, use_) in ring.iter().enumerate() {
        if edge_source(use_.edge_id).is_err()
            || vertices(use_)[1] != vertices(&ring[(at + 1) % ring.len()])[0]
        {
            return Err(Error::RegionClassification(
                "labels.loop_identity: 原Loop端口不闭合或来源缺失",
            ));
        }
        let [a, b] = vertices(use_);
        segments.push((vertex_uv(a)?, vertex_uv(b)?));
    }
    // 这里只求原有限f32离散边界的精确符号；真实有理新区域面积仍走原true bounds/Audit。
    let sign = rcmg_geometry::oriented_line_area_exact_f32(segments)
        .map_err(|_| Error::RegionClassification("labels.area: 原UV环精确面积无资格"))?
        .sign();
    if sign == 0 {
        return Err(Error::RegionClassification(
            "labels.zero_ring: 原UV环面积为零",
        ));
    }
    Ok(sign > 0)
}

pub(super) fn reverse_region(region: &mut rcmg_topo::PlanarBRepRegion) {
    for ring in core::iter::once(&mut region.outer).chain(&mut region.inner) {
        ring.reverse();
        for use_ in ring {
            use_.edge.orientation = match use_.edge.orientation {
                rcmg_topo::EdgeOrientation::Forward => rcmg_topo::EdgeOrientation::Reversed,
                rcmg_topo::EdgeOrientation::Reversed => rcmg_topo::EdgeOrientation::Forward,
            };
        }
    }
}

#[cfg(test)]
mod tests;

pub(super) fn owner_error(error: rcmg_topo::planar_arrangement::PlanarFaceOwnerError) -> Error {
    match error {
        rcmg_topo::planar_arrangement::PlanarFaceOwnerError::Budget
        | rcmg_topo::planar_arrangement::PlanarFaceOwnerError::CapacityOverflow => Error::Budget,
        rcmg_topo::planar_arrangement::PlanarFaceOwnerError::InvalidTopology => {
            Error::RegionClassification("labels.InvalidTopology: 原图或wall来源无效")
        }
        rcmg_topo::planar_arrangement::PlanarFaceOwnerError::InvalidSeed => {
            Error::RegionClassification("labels.InvalidSeed: 原材料侧种子无效")
        }
        rcmg_topo::planar_arrangement::PlanarFaceOwnerError::ConflictingOwners => {
            Error::RegionClassification("labels.ConflictingOwners: 同一区域被多个原Face认领")
        }
        rcmg_topo::planar_arrangement::PlanarFaceOwnerError::UnboundedOwner => {
            Error::RegionClassification("labels.UnboundedOwner: 原材料侧通向无界区域")
        }
    }
}
