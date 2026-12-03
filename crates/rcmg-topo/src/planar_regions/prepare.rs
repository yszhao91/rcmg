//! 在任何BRep追加前完成预算、完整闭环引用、身份及native pcurve规划。
use super::{
    reuse::{Existing, face_key, loop_key},
    types::*,
};
use crate::{
    BRepFace, BRepLoop, BRepPCurve, BRepTopology, EdgeOrientation, FaceId, FaceSplitOccurrence,
    LoopId, SurfaceGeometry,
};
use PlanarBRepRegionError as Error;
use alloc::{collections::BTreeSet, vec::Vec};
pub(super) struct Plan {
    pub loops: Vec<BRepLoop>,
    pub faces: Vec<BRepFace>,
    pub pcurves: Vec<BRepPCurve>,
    pub report: PlanarBRepRegionAssembly,
}
pub(super) fn build(
    t: &BRepTopology,
    previous: &[FaceId],
    regions: &[PlanarBRepRegion],
    frames: impl Clone + ExactSizeIterator<Item = PlanarBRepRegionFrame>,
    max: usize,
    tolerance: Option<f32>,
) -> Result<Plan, Error> {
    if frames.len() != regions.len() {
        return Err(Error::InvalidTopology);
    }
    preflight(t, previous, regions, max)?;
    t.validate().map_err(|_| Error::InvalidTopology)?;
    super::frames::validate(t, previous, frames.clone())?;
    let mut unique = BTreeSet::new();
    for &id in previous {
        if !unique.insert(id.0) {
            return Err(Error::InvalidTopology);
        }
    }
    let old = Existing::new(t, previous)?;
    let mut plan = Plan {
        loops: Vec::new(),
        faces: Vec::new(),
        pcurves: Vec::new(),
        report: PlanarBRepRegionAssembly {
            faces: Vec::new(),
            loops: Vec::new(),
            created_faces: Vec::new(),
            created_loops: Vec::new(),
        },
    };
    let mut used_faces = BTreeSet::new();
    let mut unique_outer = BTreeSet::new();
    for (region, frame) in regions.iter().zip(frames) {
        if !unique_outer.insert(loop_key(
            true,
            region
                .outer
                .iter()
                .map(|u| (u.edge.edge_id.0, u.edge.orientation)),
        )?) {
            return Err(Error::AmbiguousIdentity);
        }
        let uses = core::iter::once(&region.outer)
            .chain(&region.inner)
            .collect::<Vec<_>>();
        let mut loops = Vec::with_capacity(uses.len());
        for (at, ring) in uses.iter().enumerate() {
            validate_ring(t, ring)?;
            if let Some(tolerance) = tolerance {
                super::frames::certify_ring(t, ring, frame, tolerance)?;
            }
            let id = match old.matching_loop(t, at == 0, ring, frame)? {
                Some(id) => id,
                None => {
                    let id = LoopId(t.loops.len() + plan.loops.len());
                    let mut l = BRepLoop::new(id, at == 0);
                    l.edges = ring.iter().map(|u| u.edge).collect();
                    plan.loops.push(l);
                    plan.report.created_loops.push(id);
                    id
                }
            };
            if loops.contains(&id) {
                return Err(Error::InvalidTopology);
            }
            loops.push(id);
        }
        let key = face_key(loops[0], &loops[1..]);
        let reused = old.faces.get(&key).copied().filter(|id| {
            let face = &t.faces[id.0];
            matches!(face.surface, SurfaceGeometry::Plane(p) if p == frame.plane)
                && face.orientation == frame.orientation
        });
        let face = if let Some(id) = reused {
            id
        } else {
            let id = FaceId(t.faces.len() + plan.faces.len());
            let mut f = BRepFace::new(id, SurfaceGeometry::Plane(frame.plane), loops[0]);
            f.orientation = frame.orientation;
            f.inner_loops = loops[1..].to_vec();
            plan.faces.push(f);
            plan.report.created_faces.push(id);
            for (&loop_id, ring) in loops.iter().zip(&uses) {
                let edges = if loop_id.0 < t.loops.len() {
                    &t.loops[loop_id.0].edges
                } else {
                    &plan.loops[loop_id.0 - t.loops.len()].edges
                };
                let first = ring
                    .iter()
                    .position(|u| u.edge == edges[0])
                    .ok_or(Error::InvalidTopology)?;
                for at in 0..edges.len() {
                    let u = &ring[(first + at) % ring.len()];
                    plan.pcurves.push(BRepPCurve {
                        face_id: id,
                        loop_id,
                        edge_index: at,
                        edge_id: u.edge.edge_id,
                        curve: u.pcurve.clone(),
                        parameter_range: u.parameter_range,
                    });
                }
            }
            id
        };
        if !used_faces.insert(face.0) {
            return Err(Error::AmbiguousIdentity);
        }
        plan.report.faces.push(face);
        plan.report.loops.push(loops);
    }
    // 同一原生表计数Owner审核结果增量；不clone原源，也不在区域适配复制公式。
    let appended = crate::ExactBRepEntryView {
        loops: &plan.loops,
        faces: &plan.faces,
        pcurves: &plan.pcurves,
        ..Default::default()
    }
    .entry_count()
    .map_err(|_| Error::Budget)?;
    let output = crate::exact_brep_entry_count(t)
        .map_err(|_| Error::Budget)?
        .checked_add(appended)
        .ok_or(Error::Budget)?;
    if output > max {
        return Err(Error::Budget);
    }
    Ok(plan)
}
fn validate_ring(t: &BRepTopology, ring: &[FaceSplitOccurrence]) -> Result<(), Error> {
    if ring.is_empty() {
        return Err(Error::InvalidTopology);
    }
    let mut edges = BTreeSet::new();
    let mut first = None;
    let mut tail = None;
    for u in ring {
        let e = t
            .edges
            .get(u.edge.edge_id.0)
            .ok_or(Error::InvalidTopology)?;
        if !edges.insert(u.edge.edge_id.0) {
            return Err(Error::InvalidTopology);
        }
        if u.parameter_range != e.parameter_range
            || u.pcurve.validate().is_err()
            || !u.parameter_range.0.is_finite()
            || !u.parameter_range.1.is_finite()
            || u.parameter_range.0 == u.parameter_range.1
        {
            return Err(Error::InvalidPCurve);
        }
        let (a, b) = match u.edge.orientation {
            EdgeOrientation::Forward => (e.start_vertex, e.end_vertex),
            EdgeOrientation::Reversed => (e.end_vertex, e.start_vertex),
        };
        if tail.is_some_and(|v| v != a) {
            return Err(Error::InvalidTopology);
        }
        first.get_or_insert(a);
        tail = Some(b);
    }
    if tail != first {
        return Err(Error::InvalidTopology);
    }
    Ok(())
}
fn preflight(
    t: &BRepTopology,
    previous: &[FaceId],
    regions: &[PlanarBRepRegion],
    max: usize,
) -> Result<(), Error> {
    let mut count = crate::exact_brep_entry_count(t).map_err(|_| Error::Budget)?;
    for n in core::iter::once(previous.len())
        .chain(core::iter::once(regions.len()))
        .chain(regions.iter().map(|r| r.inner.len()))
        .chain(
            regions
                .iter()
                .flat_map(|r| core::iter::once(&r.outer).chain(&r.inner))
                .map(Vec::len),
        )
    {
        count = count.checked_add(n).ok_or(Error::Budget)?;
    }
    if count > max {
        return Err(Error::Budget);
    }
    Ok(())
}
