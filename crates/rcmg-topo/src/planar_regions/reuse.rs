//! 仅按完整有向EdgeUses/native出现位置复用原Loop/Face，不按面积或近坐标猜身份。
use super::types::PlanarBRepRegionError as Error;
use crate::{BRepPCurve, BRepTopology, EdgeOrientation, FaceId, FaceSplitOccurrence, LoopId};
use alloc::{collections::BTreeMap, vec::Vec};
pub(super) type LoopKey = (bool, Vec<(usize, bool)>);
pub(super) type FaceKey = (usize, Vec<usize>);
pub(super) struct Existing<'a> {
    pub loops: BTreeMap<LoopKey, (LoopId, FaceId)>,
    pub faces: BTreeMap<FaceKey, FaceId>,
    pcurves: BTreeMap<(usize, usize, usize), &'a BRepPCurve>,
}
impl<'a> Existing<'a> {
    pub fn new(t: &'a BRepTopology, faces: &[FaceId]) -> Result<Self, Error> {
        let mut result = Self {
            loops: BTreeMap::new(),
            faces: BTreeMap::new(),
            pcurves: BTreeMap::new(),
        };
        for p in &t.pcurves {
            if result
                .pcurves
                .insert((p.face_id.0, p.loop_id.0, p.edge_index), p)
                .is_some()
            {
                return Err(Error::InvalidPCurve);
            }
        }
        for &face in faces {
            let f = t.faces.get(face.0).ok_or(Error::InvalidTopology)?;
            let key = face_key(f.outer_loop, &f.inner_loops);
            if result.faces.insert(key, face).is_some() {
                return Err(Error::AmbiguousIdentity);
            }
            for &loop_id in core::iter::once(&f.outer_loop).chain(&f.inner_loops) {
                let l = t.loops.get(loop_id.0).ok_or(Error::InvalidTopology)?;
                let key = loop_key(
                    l.is_outer,
                    l.edges.iter().map(|e| (e.edge_id.0, e.orientation)),
                )?;
                if result
                    .loops
                    .get(&key)
                    .is_some_and(|(old, _)| *old != loop_id)
                {
                    return Err(Error::AmbiguousIdentity);
                }
                result.loops.entry(key).or_insert((loop_id, face));
            }
        }
        Ok(result)
    }
    pub fn matching_loop(
        &self,
        t: &BRepTopology,
        outer: bool,
        uses: &[FaceSplitOccurrence],
        frame: super::types::PlanarBRepRegionFrame,
    ) -> Result<Option<LoopId>, Error> {
        let key = loop_key(
            outer,
            uses.iter().map(|u| (u.edge.edge_id.0, u.edge.orientation)),
        )?;
        let Some(&(loop_id, face)) = self.loops.get(&key) else {
            return Ok(None);
        };
        let f = &t.faces[face.0];
        if !matches!(f.surface, crate::SurfaceGeometry::Plane(p) if p == frame.plane)
            || f.orientation != frame.orientation
        {
            return Ok(None);
        }
        let ring = &t.loops[loop_id.0];
        let start = uses
            .iter()
            .position(|u| u.edge == ring.edges[0])
            .ok_or(Error::InvalidTopology)?;
        for (at, edge) in ring.edges.iter().enumerate() {
            let requested = &uses[(start + at) % uses.len()];
            let old = self
                .pcurves
                .get(&(face.0, loop_id.0, at))
                .ok_or(Error::InvalidPCurve)?;
            if requested.edge != *edge
                || old.edge_id != edge.edge_id
                || old.curve != requested.pcurve
                || old.parameter_range != requested.parameter_range
            {
                return Ok(None);
            }
        }
        Ok(Some(loop_id))
    }
}
pub(super) fn face_key(outer: LoopId, inner: &[LoopId]) -> FaceKey {
    let mut holes = inner.iter().map(|id| id.0).collect::<Vec<_>>();
    holes.sort_unstable();
    (outer.0, holes)
}
pub(super) fn loop_key(
    outer: bool,
    edges: impl Iterator<Item = (usize, EdgeOrientation)>,
) -> Result<LoopKey, Error> {
    let mut key = edges
        .map(|(id, o)| (id, o == EdgeOrientation::Reversed))
        .collect::<Vec<_>>();
    let pivot = key
        .iter()
        .enumerate()
        .min_by_key(|(_, e)| **e)
        .map(|(i, _)| i)
        .ok_or(Error::InvalidTopology)?;
    key.rotate_left(pivot);
    Ok((outer, key))
}
