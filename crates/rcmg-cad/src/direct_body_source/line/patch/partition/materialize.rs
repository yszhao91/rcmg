//! 原源原子序号经唯一批切映射恢复EdgeUses，随后调用原OpenFaceSplit。
use super::super::super::junctions::publish::SourceEdges;
use super::*;
use rcmg_topo::{BRepTopology, FaceSplitOccurrence, OrientedEdge, SurfaceGeometry};

pub(in crate::direct_body_source::line::patch) fn apply(
    topology: &mut BRepTopology,
    mappings: &SourceEdges,
    splits: &Splits,
    tolerance: f32,
) -> Result<Vec<(FaceId, Vec<FaceId>)>, Error> {
    let mut changed = Vec::new();
    let audits = splits
        .iter()
        .map(|(face, _)| {
            super::super::super::super::imprint::area::PartitionAudit::new(
                topology, *face, tolerance,
            )
            .map(|audit| (*face, audit))
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    for (face, parts) in splits {
        let SurfaceGeometry::Plane(plane) = topology.faces[face.0].surface else {
            return Err(Error::UnsupportedSource);
        };
        let separator = parts
            .iter()
            .map(|part| {
                let id = match mappings.get(&part.source) {
                    Some(children) => *children
                        .get(part.ordinal)
                        .ok_or(Error::UnsupportedIntersection)?,
                    None if part.ordinal == 0 => part.source,
                    None => return Err(Error::UnsupportedIntersection),
                };
                let edge = topology
                    .edges
                    .get(id.0)
                    .ok_or(Error::UnsupportedIntersection)?;
                Ok(FaceSplitOccurrence {
                    edge: if part.reversed {
                        OrientedEdge::reversed(id)
                    } else {
                        OrientedEdge::forward(id)
                    },
                    pcurve: crate::exact_planar_pcurve::project_planar_curve(
                        &edge.curve,
                        edge.parameter_range,
                        plane,
                        tolerance,
                    )
                    .map_err(SourceError::PlanarCoordinates)?,
                    parameter_range: edge.parameter_range,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let result =
            rcmg_topo::split_brep_face_by_open_chain_in_place(topology, *face, &separator, &[])
                .map_err(Error::OpenFaceSplit)?;
        let faces = alloc::vec![result.first_face, result.second_face];
        audits
            .get(face)
            .ok_or(Error::UnsupportedRegion)?
            .validate(topology, faces.iter().copied())?;
        changed.push((*face, faces));
    }
    Ok(changed)
}
