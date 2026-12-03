use super::types::*;
use crate::{BRepTopology, EdgeId, EdgeOrientation, FaceId, FaceOrientation, LoopId, OrientedEdge};
use BRepEdgeEraseError as Error;
use alloc::{collections::BTreeSet, vec, vec::Vec};

pub(crate) struct Dart {
    pub face: usize,
    pub loop_id: LoopId,
    pub edge_index: usize,
    pub edge: OrientedEdge,
    next: usize,
}
pub(crate) struct Darts {
    pub items: Vec<Dart>,
    pub by_edge: Vec<Vec<usize>>,
    by_face: Vec<Vec<usize>>,
}
pub(crate) struct Workspace {
    canceled: Vec<bool>,
    twins: Vec<Option<usize>>,
    visited: Vec<usize>,
    marks: Vec<usize>,
    stamp: usize,
}
impl Workspace {
    pub(crate) fn new(len: usize) -> Self {
        Self {
            canceled: vec![false; len],
            twins: vec![None; len],
            visited: vec![usize::MAX; len],
            marks: vec![usize::MAX; len],
            stamp: 0,
        }
    }
    fn stamp(&mut self) -> Result<usize, Error> {
        let stamp = self.stamp;
        self.stamp = self
            .stamp
            .checked_add(1)
            .filter(|n| *n != usize::MAX)
            .ok_or(Error::Budget)?;
        Ok(stamp)
    }
}
pub(crate) fn opposite(v: EdgeOrientation) -> EdgeOrientation {
    if v == EdgeOrientation::Forward {
        EdgeOrientation::Reversed
    } else {
        EdgeOrientation::Forward
    }
}
impl Darts {
    pub(crate) fn build(t: &BRepTopology) -> Result<Self, Error> {
        let mut this = Self {
            items: Vec::new(),
            by_edge: vec![Vec::new(); t.edges.len()],
            by_face: vec![Vec::new(); t.faces.len()],
        };
        for (f, face) in t.faces.iter().enumerate() {
            for id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
                let ring = t.loops.get(id.0).ok_or(Error::InvalidTopology)?;
                if ring.edges.is_empty() {
                    return Err(Error::InvalidTopology);
                }
                let base = this.items.len();
                let reverse = face.orientation == FaceOrientation::Reversed;
                for i in 0..ring.edges.len() {
                    let edge_index = if reverse { ring.edges.len() - 1 - i } else { i };
                    let mut edge = ring.edges[edge_index];
                    if reverse {
                        edge.orientation = opposite(edge.orientation);
                    }
                    let at = this.items.len();
                    this.by_edge
                        .get_mut(edge.edge_id.0)
                        .ok_or(Error::InvalidTopology)?
                        .push(at);
                    this.by_face[f].push(at);
                    this.items.push(Dart {
                        face: f,
                        loop_id: id,
                        edge_index,
                        edge,
                        next: base + (i + 1) % ring.edges.len(),
                    });
                }
                for i in base..this.items.len() {
                    let endpoints = |dart: &Dart| {
                        let e = t
                            .edges
                            .get(dart.edge.edge_id.0)
                            .ok_or(Error::InvalidTopology)?;
                        if t.vertices.get(e.start_vertex.0).is_none()
                            || t.vertices.get(e.end_vertex.0).is_none()
                        {
                            return Err(Error::InvalidTopology);
                        }
                        Ok(if dart.edge.orientation == EdgeOrientation::Forward {
                            (e.start_vertex, e.end_vertex)
                        } else {
                            (e.end_vertex, e.start_vertex)
                        })
                    };
                    if endpoints(&this.items[i])?.1 != endpoints(&this.items[this.items[i].next])?.0
                    {
                        return Err(Error::InvalidTopology);
                    }
                }
            }
        }
        Ok(this)
    }

    /// 只准备调用方指定的双生消去；不把未指定的周期接缝当作平面桥抵消。
    pub(crate) fn cancel_selected(
        &self,
        faces: &[FaceId],
        selected: &BTreeSet<EdgeId>,
        work: &mut Workspace,
    ) -> Result<Vec<usize>, Error> {
        let members = faces.iter().map(|f| f.0).collect::<BTreeSet<_>>();
        let active = faces
            .iter()
            .flat_map(|f| self.by_face[f.0].iter().copied())
            .collect::<Vec<_>>();
        for &i in &active {
            let dart = &self.items[i];
            let uses = &self.by_edge[dart.edge.edge_id.0];
            if let [a, b] = uses.as_slice() {
                let other = if *a == i { *b } else { *a };
                if members.contains(&self.items[other].face) {
                    if dart.edge.orientation == self.items[other].edge.orientation {
                        return Err(Error::InvalidTopology);
                    }
                    work.twins[i] = Some(other);
                }
            }
            if selected.contains(&dart.edge.edge_id) {
                if work.twins[i].is_none() {
                    return Err(Error::InvalidTopology);
                }
                work.canceled[i] = true;
            }
        }
        Ok(active)
    }

    pub(crate) fn boundaries(
        &self,
        faces: &[FaceId],
        selected: &BTreeSet<EdgeId>,
        work: &mut Workspace,
    ) -> Result<Vec<Vec<OrientedEdge>>, Error> {
        let active = self.cancel_selected(faces, selected, work)?;
        let walks = self.trace(&active, work)?;
        for walk in &walks {
            let stamp = work.stamp()?;
            let net = crate::net_twin_walk(walk, &mut work.marks, stamp, |i| work.twins[i])
                .map_err(|_| Error::InvalidTopology)?;
            let retained = net.into_iter().collect::<BTreeSet<_>>();
            for i in walk {
                if !retained.contains(i) {
                    work.canceled[*i] = true;
                }
            }
        }
        // 同域的未删非桥不能被任意抵消；完整闭轮廓必须仍有自己的面域。
        for i in &active {
            if !work.canceled[*i] && work.twins[*i].is_some() {
                return Err(Error::InconsistentEmbeddedDomain(
                    self.items[*i].edge.edge_id,
                ));
            }
        }
        self.trace(&active, work).map(|walks| {
            walks
                .into_iter()
                .map(|walk| walk.into_iter().map(|i| self.items[i].edge).collect())
                .collect()
        })
    }

    pub(crate) fn trace(
        &self,
        active: &[usize],
        work: &mut Workspace,
    ) -> Result<Vec<Vec<usize>>, Error> {
        let stamp = work.stamp()?;
        let mut result = Vec::new();
        for &seed in active {
            if work.canceled[seed] || work.visited[seed] == stamp {
                continue;
            }
            let mut walk = Vec::new();
            let mut at = seed;
            loop {
                if work.visited[at] == stamp {
                    return Err(Error::InvalidTopology);
                }
                work.visited[at] = stamp;
                walk.push(at);
                let mut next = self.items[at].next;
                let mut steps = 0;
                while work.canceled[next] {
                    next = self.items[work.twins[next].ok_or(Error::InvalidTopology)?].next;
                    steps += 1;
                    if steps > self.items.len() {
                        return Err(Error::InvalidTopology);
                    }
                }
                at = next;
                if at == seed {
                    break;
                }
                if walk.len() > active.len() {
                    return Err(Error::InvalidTopology);
                }
            }
            result.push(walk);
        }
        Ok(result)
    }
}
