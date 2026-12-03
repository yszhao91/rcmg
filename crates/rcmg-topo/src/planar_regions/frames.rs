//! 异native框Region的严格几何组/有效sense及原完整trim认证；不做参数投影或身份猜测。
use super::types::{PlanarBRepRegionError as Error, PlanarBRepRegionFrame};
use crate::{
    BRepTopology, CurveGeometry, FaceId, FaceOrientation, FaceSplitOccurrence, ParametricCurve2D,
    SurfaceGeometry,
};
use rcmg_surface::PlaneSurface;

pub(super) fn validate(
    t: &BRepTopology,
    previous: &[FaceId],
    frames: impl Iterator<Item = PlanarBRepRegionFrame>,
) -> Result<(), Error> {
    let mut first = None;
    for frame in previous
        .iter()
        .map(|id| {
            let f = t.faces.get(id.0).ok_or(Error::InvalidTopology)?;
            let SurfaceGeometry::Plane(plane) = f.surface else {
                return Err(Error::InvalidTopology);
            };
            Ok(PlanarBRepRegionFrame {
                plane,
                orientation: f.orientation,
            })
        })
        .chain(frames.map(Ok))
    {
        let frame = frame?;
        if let Some(old) = first {
            compatible(old, frame)?;
        } else {
            first = Some(frame);
        }
    }
    Ok(())
}
fn compatible(a: PlanarBRepRegionFrame, b: PlanarBRepRegionFrame) -> Result<(), Error> {
    use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32 as relation;
    let frame = |p: PlaneSurface<f32>| [p.origin, p.u_axis, p.v_axis];
    let x = frame(a.plane);
    let y = frame(b.plane);
    let same = relation(x, y).map_err(|_| Error::InvalidTopology)?;
    let reverse = relation(x, [y[0], y[1], -y[2]]).map_err(|_| Error::InvalidTopology)?;
    let reversed = |o| o == FaceOrientation::Reversed;
    if (!same && !reverse) || (reversed(a.orientation) ^ reversed(b.orientation)) == same {
        return Err(Error::InvalidTopology);
    }
    Ok(())
}
pub(super) fn certify_ring(
    t: &BRepTopology,
    ring: &[FaceSplitOccurrence],
    frame: PlanarBRepRegionFrame,
    tolerance: f32,
) -> Result<(), Error> {
    for use_ in ring {
        let edge = t
            .edges
            .get(use_.edge.edge_id.0)
            .ok_or(Error::InvalidTopology)?;
        let CurveGeometry::Line { start, end } = edge.curve else {
            return Err(Error::InvalidPCurve);
        };
        let ParametricCurve2D::Line { origin, direction } = use_.pcurve else {
            return Err(Error::InvalidPCurve);
        };
        if !rcmg_geometry::projection::certify_planar_line_within_f32(
            [frame.plane.origin, frame.plane.u_axis, frame.plane.v_axis],
            [origin, direction],
            [start, end],
            [use_.parameter_range.0, use_.parameter_range.1],
            tolerance,
        )
        .map_err(|_| Error::InvalidPCurve)?
        {
            return Err(Error::InvalidPCurve);
        }
    }
    Ok(())
}
