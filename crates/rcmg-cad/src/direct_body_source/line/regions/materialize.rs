//! 将同一次DCEL净边界和原TX映射投影为真实EdgeUses，装配/压实仍只有Topo Owner。
use super::*;
use alloc::collections::BTreeMap;
use rcmg_topo::{
    BRepTopology, EdgeId, FaceSplitOccurrence, OrientedEdge, PlanarBRepRegion,
    assemble_planar_brep_regions_with_frames_in_place,
    planar_arrangement::{PlanarArrangement, PlanarRegionBoundary},
};
type SourceEdges = super::super::junctions::publish::SourceEdges;
pub(super) struct Plan<'a> {
    pub old_faces: &'a [FaceId],
    pub owners: &'a [Option<FaceId>],
    pub domains: &'a domains::Domains,
    pub graph: &'a PlanarArrangement<usize>,
    pub boundaries: &'a [PlanarRegionBoundary],
    pub new_id: usize,
    pub budget: Budget,
    pub native_curves: &'a alloc::collections::BTreeMap<EdgeId, rcmg_topo::ParametricCurve2D>,
    pub original_roots: &'a [rcmg_topo::ExactTopologyEntity],
}
pub(super) fn apply(
    t: &mut BRepTopology,
    mappings: &SourceEdges,
    aliases: &BTreeMap<EdgeId, EdgeId>,
    plan: &Plan<'_>,
) -> Result<super::super::junctions::publish::RegionPublication, Error> {
    let Plan {
        old_faces,
        owners,
        domains,
        graph,
        boundaries,
        new_id,
        budget,
        original_roots,
        native_curves,
    } = *plan;
    if owners.len() != boundaries.len() || owners.len() != graph.faces.len() {
        return Err(Error::RegionClassification(
            "labels.face_count: 材料归属与原图区域不一致",
        ));
    }
    let atoms = atoms(graph, mappings, aliases)?;
    let occurrence = |half: usize| -> Result<FaceSplitOccurrence, Error> {
        let h = &graph.half_edges[half];
        let lo = h.parameter_start.min(h.parameter_end);
        let hi = h.parameter_start.max(h.parameter_end);
        let edge = *atoms
            .get(&span_key(h.source_id, lo, hi))
            .ok_or(Error::UncertifiedJunction)?;
        let source = &t.edges[edge.0];
        let pcurve = native_curves
            .get(&EdgeId(h.source_id))
            .ok_or(Error::UncertifiedJunction)?
            .clone();
        Ok(FaceSplitOccurrence {
            edge: if h.parameter_start < h.parameter_end {
                OrientedEdge::forward(edge)
            } else {
                OrientedEdge::reversed(edge)
            },
            pcurve,
            parameter_range: source.parameter_range,
        })
    };
    // 原生pcurve采用物理atom的代表来源；不能由pending别名覆盖旧carrier参数。
    let origins = graph
        .half_edges
        .iter()
        .enumerate()
        .filter(|(at, half)| *at < half.twin)
        .map(|(_, h)| {
            let child = *atoms
                .get(&span_key(
                    h.source_id,
                    h.parameter_start.min(h.parameter_end),
                    h.parameter_start.max(h.parameter_end),
                ))
                .ok_or(Error::UncertifiedJunction)?;
            Ok((child, EdgeId(h.source_id)))
        })
        .collect::<Result<BTreeMap<_, _>, Error>>()?;
    let mut regions = Vec::new();
    let mut frames = Vec::new();
    let mut touched = Vec::new();
    for (boundary, &owner) in boundaries.iter().zip(owners) {
        let outer = boundary
            .outer
            .iter()
            .map(|&h| occurrence(h))
            .collect::<Result<Vec<_>, _>>()?;
        let inner = boundary
            .inner
            .iter()
            .map(|ring| {
                ring.iter()
                    .map(|&h| occurrence(h))
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;
        // 新内环只围成其内侧cell，不能借此复活外侧原void annulus。
        let mut added = false;
        for &half in &boundary.outer {
            added |= junctions::pending_only(graph, half, new_id)?;
        }
        touched.push(added);
        let mut region = PlanarBRepRegion { outer, inner };
        frames.push(domains.native_region(owner, &mut region, &origins)?);
        regions.push(region);
    }
    let report = assemble_planar_brep_regions_with_frames_in_place(
        t,
        old_faces,
        &regions,
        &frames,
        budget.max_source_elements,
        domains.tolerance,
    )
    .map_err(|error| match error {
        rcmg_topo::PlanarBRepRegionError::Budget => Error::Budget,
        other => Error::RegionAssembly(other),
    })?;
    let mut outputs = Vec::new();
    let mut primary = Vec::new();
    for (at, &face) in report.faces.iter().enumerate() {
        let owner = owners[at];
        if owner.is_some() || touched[at] {
            if report.created_faces.contains(&face) && touched[at] {
                primary.push(face);
            }
            outputs.push((face, owner));
        }
    }
    let changes = domains.validate(t, &outputs)?;
    let ownership = ownership::seeds(t, old_faces, &outputs, original_roots, aliases, budget)?;
    Ok(super::super::junctions::publish::RegionPublication {
        changes,
        seeds: Some(ownership.seeds),
        shell_changes: ownership.shell_changes,
        retired_loops: Vec::new(),
        primary_face: if primary.len() == 1 {
            Some(primary[0])
        } else {
            None
        },
    })
}

use crate::direct_body_source::planar_lines::{native_atoms as atoms, span_key};
