//! 原派生BRep的单一关联快照；只借用作者ID，不按坐标焊接，不证明空间嵌入。
use super::{BRep, EdgeIndex, FaceIndex, VertexIndex, ring_uses};
use crate::BRepOperationError as Error;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

/// 一个借用快照的逻辑工作上限，不承诺字节数或墙钟时限。
const MAX_WORK: usize = 32_000_000;
pub(crate) fn charge(used: &mut usize, amount: usize) -> Result<(), Error> {
    *used = used
        .checked_add(amount)
        .filter(|n| *n <= MAX_WORK)
        .ok_or(Error::Budget)?;
    Ok(())
}

/// 每条边最多两个面use；方向来自原环次序，不等同实体外向证书。
type EdgeUses = [Option<(FaceIndex, bool)>; 2];
/// 关联表与原不可变输入同时存活，后续投影无需重新扫描一套关联规则。
pub(crate) struct BoundaryIncidence<'a> {
    pub(crate) brep: &'a BRep,
    pub(crate) faces: &'a [FaceIndex],
    edges: BTreeMap<EdgeIndex, EdgeUses>,
    links: BTreeMap<VertexIndex, Vec<(EdgeIndex, EdgeIndex)>>,
}
impl<'a> BoundaryIncidence<'a> {
    pub(crate) fn collect(brep: &'a BRep, faces: &'a [FaceIndex]) -> Result<Self, Error> {
        let mut used = 0;
        Self::collect_with_work(brep, faces, &mut |n| charge(&mut used, n))
    }

    pub(crate) fn collect_with_work(
        brep: &'a BRep,
        faces: &'a [FaceIndex],
        work: &mut impl FnMut(usize) -> Result<(), Error>,
    ) -> Result<Self, Error> {
        work(faces.len())?;
        let mut result = Self {
            brep,
            faces,
            edges: BTreeMap::new(),
            links: BTreeMap::new(),
        };
        let mut seen = BTreeSet::new();
        for &id in faces {
            if !seen.insert(id) {
                return Err(Error::InvalidLoop(id));
            }
            let face = brep.faces.get(id).ok_or(Error::FaceNotFound(id))?;
            let mut face_edges = BTreeSet::new();
            for ring in core::iter::once(&face.outer_loop).chain(face.inner_loops.iter()) {
                work(ring.len())?;
                // 坏索引保留索引错误，不能被归为普通开环或成功。
                for &edge in ring {
                    let edge = brep.edges.get(edge).ok_or(Error::EdgeNotFound(edge))?;
                    for v in [edge.start, edge.end] {
                        let p = brep
                            .vertices
                            .get(v)
                            .ok_or(Error::VertexNotFound(v))?
                            .position;
                        if !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() {
                            return Err(Error::NonFinitePosition(v));
                        }
                    }
                }
                let uses = ring_uses(brep, ring).map_err(|()| Error::InvalidLoop(id))?;
                for (i, &(edge, forward)) in uses.iter().enumerate() {
                    if !face_edges.insert(edge) {
                        return Err(Error::NonManifoldEdge(edge));
                    }
                    let slots = result.edges.entry(edge).or_insert([None, None]);
                    let slot = if slots[0].is_none() {
                        0
                    } else if slots[1].is_none() {
                        1
                    } else {
                        return Err(Error::NonManifoldEdge(edge));
                    };
                    slots[slot] = Some((id, forward));
                    let source = &brep.edges[edge];
                    let vertex = if forward { source.start } else { source.end };
                    let previous = uses[(i + uses.len() - 1) % uses.len()].0;
                    result
                        .links
                        .entry(vertex)
                        .or_default()
                        .push((previous, edge));
                }
            }
        }
        Ok(result)
    }

    pub(crate) fn boundary_edges(&self) -> impl Iterator<Item = EdgeIndex> + '_ {
        self.edges
            .iter()
            .filter(|(_, uses)| uses[1].is_none())
            .map(|(&id, _)| id)
    }
    pub(crate) fn is_closed(&self) -> bool {
        !self.faces.is_empty() && self.edges.values().all(|uses| uses[1].is_some())
    }

    /// 顶点link必须是单条路径或单个环；边use计数不足以发现夹点。
    pub(crate) fn check_manifold(
        &self,
        work: &mut impl FnMut(usize) -> Result<(), Error>,
    ) -> Result<(), Error> {
        for (&vertex, links) in &self.links {
            work(links.len())?;
            let mut neighbors = BTreeMap::<EdgeIndex, [Option<EdgeIndex>; 2]>::new();
            for &(a, b) in links {
                for (from, to) in [(a, b), (b, a)] {
                    let slots = neighbors.entry(from).or_insert([None, None]);
                    if slots[0].is_none() {
                        slots[0] = Some(to);
                    } else if slots[1].is_none() {
                        slots[1] = Some(to);
                    } else {
                        return Err(Error::NonManifoldVertex(vertex));
                    }
                }
            }
            let Some(start) = neighbors
                .iter()
                .find(|(_, n)| n[1].is_none())
                .or_else(|| neighbors.first_key_value())
                .map(|(&id, _)| id)
            else {
                return Err(Error::NonManifoldVertex(vertex));
            };
            let mut seen = BTreeSet::new();
            let mut previous = None;
            let mut at = start;
            while seen.insert(at) {
                work(1)?;
                let next = neighbors[&at]
                    .into_iter()
                    .flatten()
                    .find(|&n| Some(n) != previous);
                let Some(next) = next else {
                    break;
                };
                previous = Some(at);
                at = next;
            }
            if seen.len() != neighbors.len() {
                return Err(Error::NonManifoldVertex(vertex));
            }
        }
        Ok(())
    }

    /// 仅检查给定环的局部一致性，不推断壳的外向或内外嵌套。
    pub(crate) fn check_orientation(
        &self,
        work: &mut impl FnMut(usize) -> Result<(), Error>,
    ) -> Result<(), Error> {
        for (&edge, uses) in &self.edges {
            work(1)?;
            if let [Some((_, a)), Some((_, b))] = uses
                && a == b
            {
                return Err(Error::InconsistentOrientation(edge));
            }
        }
        Ok(())
    }
}
