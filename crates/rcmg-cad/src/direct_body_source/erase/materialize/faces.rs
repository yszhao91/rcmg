//! 合面稳定表与原生pcurve适配；不实现通用相交、焊接、图遍历。
use super::super::super::{
    DirectBodyEdgeUse, DirectBodyLoop, DirectBodyPCurve, DirectBodyPCurveGeometry,
};
use super::*;
use rcmg_topo::{
    ExactParameterFaceDomain, ExactParameterLoop, OrientedPCurveSegment, ParametricCurve2D,
};
mod rings;

pub(super) fn apply(
    previous: &DirectBodySource,
    plan: &Plan,
    trial: &mut Trial,
) -> Result<(), Error> {
    let mut removed = plan
        .topology
        .invalid_faces
        .iter()
        .map(|f| previous.faces[f.0].id.clone())
        .collect::<BTreeSet<_>>();
    for domain in &plan.topology.merged_domains {
        let old_keys = domain
            .sources
            .iter()
            .flat_map(|f| {
                let face = &previous.faces[f.0];
                core::iter::once(&face.outer_loop).chain(face.inner_loops.iter())
            })
            .map(|id| {
                let ring = &previous.loops[plan.decoded.index[id].index];
                (rings::key(&ring.edges), id.clone())
            })
            .collect::<BTreeMap<_, _>>();
        let at = domain.sources[0].0;
        let original = &previous.faces[at];
        let rcmg_topo::SurfaceGeometry::Plane(plane) = plan.decoded.topology.faces[at].surface
        else {
            return Err(Error::Topology(
                rcmg_topo::BRepEdgeEraseError::InvalidTopology,
            ));
        };
        let mut parameters = Vec::new();
        let mut rings = Vec::new();
        for boundary in &domain.boundaries {
            let mut segments = Vec::new();
            let mut uses = Vec::new();
            let mut pcurves = Vec::new();
            for (i, e) in boundary.iter().enumerate() {
                let edge = &plan.decoded.topology.edges[e.edge_id.0];
                let curve = crate::exact_planar_pcurve::project_planar_curve(
                    &edge.curve,
                    edge.parameter_range,
                    plane,
                    previous.tolerance,
                )
                .map_err(super::super::super::DirectBodySourceError::PlanarCoordinates)?;
                let reversed = e.orientation == rcmg_topo::EdgeOrientation::Reversed;
                let stable = &previous.edges[e.edge_id.0].id;
                uses.push(DirectBodyEdgeUse {
                    edge_id: stable.clone(),
                    reversed,
                });
                segments.push(OrientedPCurveSegment {
                    curve: curve.clone(),
                    parameter_range: edge.parameter_range,
                    reversed,
                });
                let geometry = match curve {
                    ParametricCurve2D::Line { origin, direction } => {
                        DirectBodyPCurveGeometry::Line { origin, direction }
                    }
                    _ => DirectBodyPCurveGeometry::NativePlanarProjection,
                };
                pcurves.push(DirectBodyPCurve {
                    face_id: String::new(),
                    loop_id: String::new(),
                    edge_id: stable.clone(),
                    edge_index: i,
                    geometry,
                    parameter_range: [edge.parameter_range.0, edge.parameter_range.1],
                });
            }
            parameters.push(ExactParameterLoop { segments });
            rings.push((uses, pcurves));
        }
        let reference =
            ExactParameterFaceDomain::from_topology(&plan.decoded.topology, rcmg_topo::FaceId(at))
                .map_err(Error::BoundaryDomain)?;
        let parameter_tolerance =
            crate::exact_planar_pcurve::PlanarCoordinates::try_new(plane, previous.tolerance)
                .and_then(|p| p.parameter_tolerance())
                .map_err(super::super::super::DirectBodySourceError::PlanarCoordinates)?;
        let outer = rcmg_topo::pcurve_domain::connected_parameter_outer_boundary(
            &reference.outer,
            &parameters,
            rcmg_topo::PCurveDomainOptions {
                tolerance: parameter_tolerance,
                max_depth: 20,
            },
        )
        .map_err(Error::BoundaryDomain)?;
        let face_id = trial.names.fresh();
        let mut new_face = original.clone();
        new_face.id = face_id.clone();
        new_face.inner_loops.clear();
        let mut outputs = Vec::new();
        for (i, (mut edges, mut pcurves)) in rings.into_iter().enumerate() {
            let key = rings::key(&edges);
            let existing = old_keys.get(&key).filter(|id| {
                previous.loops[plan.decoded.index[*id].index].is_outer == (i == outer)
            });
            let id = existing.cloned().unwrap_or_else(|| trial.names.fresh());
            if let Some(old) = existing {
                let first = &previous.loops[plan.decoded.index[old].index].edges[0];
                let offset = edges
                    .iter()
                    .position(|e| e == first)
                    .ok_or(Error::Topology(
                        rcmg_topo::BRepEdgeEraseError::InvalidTopology,
                    ))?;
                edges.rotate_left(offset);
                pcurves.rotate_left(offset);
                for (at, p) in pcurves.iter_mut().enumerate() {
                    p.edge_index = at;
                }
            }
            if existing.is_none() {
                trial.source.loops.push(DirectBodyLoop {
                    id: id.clone(),
                    is_outer: i == outer,
                    edges: edges.clone(),
                });
            }
            if i == outer {
                new_face.outer_loop = id.clone();
            } else {
                new_face.inner_loops.push(id.clone());
            }
            for p in &mut pcurves {
                p.face_id = face_id.clone();
                p.loop_id = id.clone();
            }
            trial.source.pcurves.extend(pcurves);
            outputs.push((id, edges));
        }
        rings::lineage(previous, &plan.decoded, domain, &outputs, trial);
        for f in &domain.sources {
            let old = previous.faces[f.0].id.clone();
            removed.insert(old.clone());
            trial.representatives.insert(f.0, face_id.clone());
            trial.relates(
                Ref {
                    kind: Kind::Face,
                    id: old,
                },
                Ref {
                    kind: Kind::Face,
                    id: face_id.clone(),
                },
            );
        }
        trial.primary.push(face_id);
        trial.source.faces.push(new_face);
    }
    trial.source.faces.retain(|f| !removed.contains(&f.id));
    trial
        .source
        .pcurves
        .retain(|p| !removed.contains(&p.face_id));
    Ok(())
}
