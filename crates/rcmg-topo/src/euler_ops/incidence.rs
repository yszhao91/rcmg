//! 从原权威边表/有序环一次构建关联；不信任可被外部直接修改的冗余缓存。
use super::BRepOperationError as Error;
use crate::{BRep, brep::ring_uses};
use alloc::{collections::BTreeSet, vec, vec::Vec};

pub(crate) struct Incidence {
    entries: usize,
    pub vertices: Vec<Vec<usize>>,
    pub edge_faces: Vec<Vec<usize>>,
    pub rings: Vec<Vec<Vec<(usize, bool)>>>,
}
pub(crate) fn preflight(brep: &BRep, maximum: usize) -> Result<usize, Error> {
    let mut total = brep
        .vertices
        .len()
        .checked_add(brep.edges.len())
        .and_then(|x| x.checked_add(brep.faces.len()))
        .ok_or(Error::Budget)?;
    if total > maximum {
        return Err(Error::Budget);
    }
    for f in &brep.faces {
        for ring in core::iter::once(&f.outer_loop).chain(&f.inner_loops) {
            total = total
                .checked_add(1)
                .and_then(|x| x.checked_add(ring.len()))
                .ok_or(Error::Budget)?;
            if total > maximum {
                return Err(Error::Budget);
            }
        }
    }
    Ok(total)
}
impl Incidence {
    pub(crate) fn build(brep: &BRep, maximum: usize) -> Result<Self, Error> {
        let entries = preflight(brep, maximum)?;
        for (id, v) in brep.vertices.iter().enumerate() {
            if !v.position.x.is_finite() || !v.position.y.is_finite() || !v.position.z.is_finite() {
                return Err(Error::NonFinitePosition(id));
            }
        }
        let mut result = Self {
            entries,
            vertices: vec![Vec::new(); brep.vertices.len()],
            edge_faces: vec![Vec::new(); brep.edges.len()],
            rings: Vec::with_capacity(brep.faces.len()),
        };
        for (id, e) in brep.edges.iter().enumerate() {
            result
                .vertices
                .get_mut(e.start)
                .ok_or(Error::VertexNotFound(e.start))?
                .push(id);
            result
                .vertices
                .get_mut(e.end)
                .ok_or(Error::VertexNotFound(e.end))?
                .push(id);
            if e.start == e.end {
                return Err(Error::DegenerateEdge(id));
            }
        }
        for (id, f) in brep.faces.iter().enumerate() {
            let mut rings = Vec::new();
            let mut seen = BTreeSet::new();
            for ring in core::iter::once(&f.outer_loop).chain(&f.inner_loops) {
                let uses = ring_uses(brep, ring).map_err(|_| Error::InvalidLoop(id))?;
                for &(edge, _) in &uses {
                    if !seen.insert(edge) || result.edge_faces[edge].len() == 2 {
                        return Err(Error::NonManifoldEdge(edge));
                    }
                    result.edge_faces[edge].push(id);
                }
                rings.push(uses);
            }
            result.rings.push(rings);
        }
        Ok(result)
    }
    pub(super) fn admit_growth(&self, extra: usize, maximum: usize) -> Result<(), Error> {
        if self.entries.checked_add(extra).ok_or(Error::Budget)? > maximum {
            return Err(Error::Budget);
        }
        Ok(())
    }
    pub(crate) fn apply(self, brep: &mut BRep) {
        for (v, edges) in brep.vertices.iter_mut().zip(self.vertices) {
            v.edges = edges;
        }
        for (e, faces) in brep.edges.iter_mut().zip(self.edge_faces) {
            e.left_face = faces.first().copied();
            e.right_face = faces.get(1).copied();
        }
    }
}
