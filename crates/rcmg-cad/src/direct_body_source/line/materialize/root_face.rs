//! 把原排列已认证的单闭圈映射到既有Edge；不重建V/E、不另求环或拟合平面。
use super::*;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepTopology, FaceId, SurfaceGeometry, planar_arrangement::PlanarArrangement};

pub(super) fn append(
    topology: &mut BRepTopology,
    plane: PlaneSurface<f32>,
    graph: &PlanarArrangement<usize>,
    boundary: &[usize],
    tolerance: f32,
) -> Result<FaceId, Error> {
    if boundary.len() < 3 {
        return Err(Error::UnsupportedRegion);
    }
    let edges = boundary
        .iter()
        .map(|&at| {
            let half = graph.half_edges.get(at).ok_or(Error::UnsupportedRegion)?;
            let edge = EdgeId(half.source_id);
            if topology.edges.get(edge.0).is_none()
                || !matches!(half.parameter_start, 0. | 1.)
                || !matches!(half.parameter_end, 0. | 1.)
                || half.parameter_start == half.parameter_end
            {
                return Err(Error::UnsupportedIntersection);
            }
            Ok(if half.parameter_start == 0. {
                OrientedEdge::forward(edge)
            } else {
                OrientedEdge::reversed(edge)
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let ring = topology.add_loop(true);
    topology.loops[ring.0].edges = edges;
    let face = topology.add_face(SurfaceGeometry::Plane(plane), ring);
    crate::populate_planar_face_pcurves(
        topology,
        face,
        plane.origin,
        plane.u_axis,
        plane.v_axis,
        tolerance,
    )
    .map_err(SourceError::PlanarCoordinates)?;
    let shell = topology.add_shell(false);
    topology.shells[shell.0].add_face(face);
    Ok(face)
}
