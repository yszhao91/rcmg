//! 共享方向曲线拉伸面的降维求交装配。
#[cfg(test)]
mod checked_tests;
mod parallel;
mod plane;
mod profile_bounds;
mod projected_profile;
mod projected_spline;
#[cfg(test)]
mod tests;
use crate::exact_face_support_intersection::SupportIntersection;
use parallel::intersect_parallel_extrusions;
use plane::intersect_plane_extrusion;
use rcmg_topo::SurfaceGeometry;
pub(crate) fn intersect(
    first: &SurfaceGeometry,
    second: &SurfaceGeometry,
    tolerance: f32,
) -> Result<Option<SupportIntersection>, crate::ExactFacePairIntersectionError> {
    match (first, second) {
        (SurfaceGeometry::Plane(plane), SurfaceGeometry::CurveExtrusion { profile, direction })
        | (SurfaceGeometry::CurveExtrusion { profile, direction }, SurfaceGeometry::Plane(plane)) =>
        {
            return Ok(intersect_plane_extrusion(
                *plane, profile, *direction, tolerance,
            ));
        }
        _ => {}
    }
    intersect_parallel_extrusions(first, second, tolerance)
}
