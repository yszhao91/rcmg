//! 已完整验证Line/Plane工作域只投影原Topo端口；不由某条入边的求值误差挑顶点。
use super::*;
use alloc::boxed::Box;
use rcmg_mesh::CertifiedF32Boundary;
use rcmg_topo::TessellatedParameterFace;
use rcmg_topo::tessellation::{
    TessellationOptions, TessellationWorkError, tessellate_loop_with_work_and_boundary,
};

pub(super) fn build(
    topology: &BRepTopology,
    face: FaceId,
    frame: &PlanarCoordinates,
    tolerance: f32,
    used: &mut usize,
) -> Result<TessellatedParameterFace, Error> {
    let face = &topology.faces[face.0];
    let mut work = |amount: usize| {
        *used = used
            .checked_add(amount)
            .ok_or(Error::OpenShellPullUnsupported("原端口边界工作量溢出"))?;
        if *used > 1_048_576 {
            Err(Error::OpenShellPullUnsupported(
                "原端口边界超过1048576资格预算",
            ))
        } else {
            Ok(())
        }
    };
    let mut ring = |id| {
        let points = tessellate_loop_with_work_and_boundary::<CertifiedF32Boundary, _>(
            topology,
            id,
            TessellationOptions {
                chord_tolerance: tolerance,
                max_curve_depth: 12,
            },
            &mut work,
        )
        .map_err(|error| match error {
            TessellationWorkError::Geometry(error) => {
                Error::ParameterBoundarySampling(Box::new(error))
            }
            TessellationWorkError::Stopped { cause, .. } => cause,
        })?;
        points
            .into_iter()
            .map(|point| frame.project_point(point).map_err(Error::PlanarCoordinates))
            .collect::<Result<Vec<_>, Error>>()
    };
    let outer = ring(face.outer_loop)?;
    let holes = face
        .inner_loops
        .iter()
        .map(|&id| ring(id))
        .collect::<Result<Vec<_>, _>>()?;
    TessellatedParameterFace::from_ordered_f32_boundary(
        outer,
        holes,
        frame
            .parameter_tolerance()
            .map_err(Error::PlanarCoordinates)?,
    )
    .map_err(Error::ParameterF32Overlap)
}
