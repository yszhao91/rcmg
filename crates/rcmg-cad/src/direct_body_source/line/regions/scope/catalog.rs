//! 完整Source/Frame/native目录构造；不以本笔编辑64或排列资格截断只读事实。
use super::*;
use crate::direct_body_source::{DirectBodyElementKind as Kind, index};
use rcmg_topo::{CurveGeometry, ExactTopologyEntity as Entity};

impl Catalog {
    pub fn root(
        source: &DirectBodySource,
        plane: crate::direct_body_source::DirectBodyPlane,
        budget: Budget,
    ) -> Result<Self, Error> {
        let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
        Self::new(
            source,
            PlaneSurface {
                origin: xyz(plane.origin),
                u_axis: xyz(plane.u_axis),
                v_axis: xyz(plane.v_axis),
            },
            None,
            budget,
        )
    }
    pub fn face(source: &DirectBodySource, id: &str, budget: Budget) -> Result<Self, Error> {
        input::check_source_budget(source, budget)?;
        let decoded = source.to_brep()?;
        let at = index::locate(&decoded.index, id, Kind::Face)?;
        let SurfaceGeometry::Plane(plane) = decoded.topology.faces[at].surface else {
            return Err(Error::UnsupportedSource);
        };
        Self::from_decoded(decoded, plane, Some(FaceId(at)), source.tolerance)
    }
    fn new(
        source: &DirectBodySource,
        plane: PlaneSurface<f32>,
        face: Option<FaceId>,
        budget: Budget,
    ) -> Result<Self, Error> {
        input::check_source_budget(source, budget)?;
        Self::from_decoded(source.to_brep()?, plane, face, source.tolerance)
    }
    fn from_decoded(
        decoded: DecodedDirectBody,
        plane: PlaneSurface<f32>,
        target: Option<FaceId>,
        tolerance: f32,
    ) -> Result<Self, Error> {
        let coordinates =
            PlanarCoordinates::try_new(plane, tolerance).map_err(SourceError::PlanarCoordinates)?;
        let options = PCurveDomainOptions {
            tolerance: coordinates
                .parameter_tolerance()
                .map_err(SourceError::PlanarCoordinates)?,
            max_depth: 12,
        };
        let (faces, mut edges, orientation) =
            frames::members(&decoded, plane, &coordinates, target)?;
        for root in &decoded.roots {
            if let Entity::Loop(id) = root {
                let related = decoded.topology.loops[id.0].edges.iter().any(|use_| {
                    let edge = &decoded.topology.edges[use_.edge_id.0];
                    [edge.start_vertex, edge.end_vertex].iter().any(|v| {
                        coordinates
                            .project_point(decoded.topology.vertices[v.0].point)
                            .is_ok()
                    })
                });
                if related {
                    return Err(Error::UnsupportedSource);
                }
            }
            if let Entity::Edge(id) = root {
                let edge = &decoded.topology.edges[id.0];
                let member = match parameters::declared_member(&decoded, plane, *id)? {
                    Some(member) => member,
                    None => {
                        let frame = [plane.origin, plane.u_axis, plane.v_axis];
                        let mut member = true;
                        for vertex in [edge.start_vertex, edge.end_vertex] {
                            member &=
                                rcmg_geometry::plane_frame_relation::point_on_plane_support_f32(
                                    frame,
                                    decoded.topology.vertices[vertex.0].point,
                                )
                                .map_err(|_| Error::UncertifiedPlaneGroup)?;
                        }
                        member
                    }
                };
                if member {
                    if !matches!(edge.curve, CurveGeometry::Line { .. }) {
                        return Err(Error::UnsupportedSource);
                    }
                    edges.insert(*id);
                }
            }
        }
        let edges = edges.into_iter().collect::<Vec<_>>();
        if edges.is_empty()
            && faces.is_empty()
            && decoded.topology.edges.is_empty()
            && decoded.topology.faces.is_empty()
            && !decoded.topology.vertices.is_empty()
        {
            return Err(Error::UnsupportedSource);
        }
        if edges.iter().any(|id| {
            !matches!(
                decoded.topology.edges[id.0].curve,
                CurveGeometry::Line { .. }
            )
        }) {
            return Err(Error::UnsupportedSource);
        }
        let parameters =
            parameters::Parameters::new(&decoded, plane, &coordinates, &edges, &faces, tolerance)?;
        Ok(Self {
            parameters,
            decoded,
            plane,
            coordinates,
            edges,
            faces,
            orientation,
            options,
        })
    }
}

#[cfg(test)]
mod tests;
