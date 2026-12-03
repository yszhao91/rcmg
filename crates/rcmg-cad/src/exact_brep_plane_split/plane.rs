use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeOrientation, FaceId, FaceOrientation, OrientedEdge,
    SurfaceGeometry,
};

use crate::populate_planar_face_pcurves;

use super::{ExactBRepPlaneSplitError, ExactBRepPlaneSplitOptions};

pub(super) fn finite_plane(
    topology: &BRepTopology,
    origin: XYZ<f32>,
    normal: XYZ<f32>,
    tolerance: f32,
) -> Result<(BRepTopology, FaceId), ExactBRepPlaneSplitError> {
    let reference = if normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let u = unit(normal.cross(reference)).ok_or(ExactBRepPlaneSplitError::PlaneConstruction)?;
    let v = normal.cross(u);
    let span = topology
        .vertices
        .iter()
        .map(|vertex| (vertex.point - origin).length())
        .fold(0.0_f32, f32::max)
        .max(1.0)
        + tolerance * 64.0;
    let corners = [
        origin - u * span - v * span,
        origin + u * span - v * span,
        origin + u * span + v * span,
        origin - u * span + v * span,
    ];
    let mut plane = BRepTopology::new();
    let vertices = corners.map(|point| plane.add_vertex(point));
    let loop_id = plane.add_loop(true);
    for index in 0..4 {
        let next = (index + 1) % 4;
        let edge = plane.add_edge(
            vertices[index],
            vertices[next],
            CurveGeometry::Line {
                start: corners[index],
                end: corners[next],
            },
            (0.0, 1.0),
        );
        plane.loops[loop_id.0].edges.push(OrientedEdge {
            edge_id: edge,
            orientation: EdgeOrientation::Forward,
        });
    }
    let face = plane.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(origin, u, v)),
        loop_id,
    );
    plane.faces[face.0].orientation = FaceOrientation::Forward;
    populate_planar_face_pcurves(&mut plane, face, origin, u, v, tolerance)
        .map_err(|_| ExactBRepPlaneSplitError::PlaneConstruction)?;
    Ok((plane, face))
}

pub(super) fn validate_input(
    topology: &BRepTopology,
    origin: XYZ<f32>,
    normal: XYZ<f32>,
    options: ExactBRepPlaneSplitOptions,
) -> Result<(), ExactBRepPlaneSplitError> {
    if topology.validate().is_err()
        || topology.solids.is_empty()
        || topology.vertices.is_empty()
        || !finite(origin)
        || !finite(normal)
        || unit(normal).is_none()
        || !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
    {
        return Err(ExactBRepPlaneSplitError::InvalidInput);
    }
    if topology.solids.len() != 1 {
        return Err(ExactBRepPlaneSplitError::MultipleSolidsUnsupported);
    }
    Ok(())
}

pub(super) fn retained_whole(min: f32, max: f32, positive: bool, t: f32) -> bool {
    if positive { min >= -t } else { max <= t }
}
pub(super) fn retained_empty(min: f32, max: f32, positive: bool, t: f32) -> bool {
    if positive { max <= t } else { min >= -t }
}
fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
pub(super) fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > 1.0e-8).then(|| value / length)
}
