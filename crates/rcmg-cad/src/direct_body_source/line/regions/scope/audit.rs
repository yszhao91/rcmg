//! 全旧图的只读发布资格；复用原区域计划/Frame，不复制Face重用匹配或创建作者。
use super::super::domains::Domains;
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};
use rcmg_topo::{
    FaceSplitOccurrence, OrientedEdge, PlanarBRepRegion,
    planar_arrangement::{PlanarArrangement, PlanarRegionBoundary},
};

pub(super) struct Changes {
    pub faces: BTreeSet<FaceId>,
    pub sources: BTreeSet<usize>,
}
pub(super) fn changed_faces(
    scope: &Catalog,
    domains: &Domains,
    graph: &PlanarArrangement<usize>,
    boundaries: &[PlanarRegionBoundary],
    owners: &[Option<FaceId>],
    budget: Budget,
) -> Result<Changes, Error> {
    let mut changed = Changes {
        faces: BTreeSet::new(),
        sources: BTreeSet::new(),
    };
    // 隐式旧T/X切点必须纳入K，同原TX一次materialize；未实体化子边不拿假EdgeId做匹配。
    for (at, _) in graph
        .half_edges
        .iter()
        .enumerate()
        .filter(|(at, h)| *at < h.twin)
    {
        let mut spans = graph.atom_sources(at).ok_or(Error::UncertifiedJunction)?;
        let span = spans.next().ok_or(Error::UncertifiedJunction)?;
        if spans.next().is_some() {
            return Err(Error::UnsupportedIntersection);
        }
        if span.parameter_start.min(span.parameter_end) != 0.
            || span.parameter_start.max(span.parameter_end) != 1.
        {
            changed.sources.insert(*span.source_id);
        }
    }
    let occurrence = |half: usize| -> Result<FaceSplitOccurrence, Error> {
        let h = &graph.half_edges[half];
        let id = EdgeId(h.source_id);
        Ok(FaceSplitOccurrence {
            edge: if h.parameter_start < h.parameter_end {
                OrientedEdge::forward(id)
            } else {
                OrientedEdge::reversed(id)
            },
            pcurve: scope.working_curve(id)?.clone(),
            parameter_range: scope.decoded.topology.edges[id.0].parameter_range,
        })
    };
    let mut regions = Vec::new();
    let mut frames = Vec::new();
    let mut parents = Vec::new();
    for (boundary, &owner) in boundaries.iter().zip(owners) {
        let Some(owner) = owner else {
            continue;
        };
        for &half in boundary.outer.iter().chain(boundary.inner.iter().flatten()) {
            if graph
                .atom_sources(half)
                .ok_or(Error::UncertifiedJunction)?
                .any(|span| changed.sources.contains(span.source_id))
            {
                changed.faces.insert(owner);
            }
        }
    }
    for (boundary, &owner) in boundaries.iter().zip(owners) {
        let Some(owner) = owner else {
            continue;
        };
        if changed.faces.contains(&owner) {
            continue;
        }
        let mut region = PlanarBRepRegion {
            outer: boundary
                .outer
                .iter()
                .map(|&h| occurrence(h))
                .collect::<Result<_, _>>()?,
            inner: boundary
                .inner
                .iter()
                .map(|ring| ring.iter().map(|&h| occurrence(h)).collect())
                .collect::<Result<_, _>>()?,
        };
        frames.push(domains.native_region(Some(owner), &mut region, &BTreeMap::new())?);
        regions.push(region);
        parents.push(owner);
    }
    let report = rcmg_topo::plan_planar_brep_regions_with_frames(
        &scope.decoded.topology,
        &scope.faces,
        &regions,
        &frames,
        budget.max_source_elements,
        domains.tolerance,
    )
    .map_err(|error| match error {
        rcmg_topo::PlanarBRepRegionError::Budget => Error::Budget,
        other => Error::RegionAssembly(other),
    })?;
    if report.faces.len() != parents.len() {
        return Err(Error::UncertifiedJunction);
    }
    let mut replacements = BTreeMap::<FaceId, Vec<FaceId>>::new();
    for (old, planned) in parents.into_iter().zip(report.faces) {
        replacements.entry(old).or_default().push(planned);
    }
    changed
        .faces
        .extend(scope.faces.iter().copied().filter(|face| {
            replacements
                .get(face)
                .is_none_or(|rows| rows.as_slice() != core::slice::from_ref(face))
        }));
    Ok(changed)
}
