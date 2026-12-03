use rcmg_core::XYZ;
use rcmg_surface::{PlaneSurface, SphericalSurface};
use rcmg_topo::SurfaceGeometry;

use super::supports_are_coincident;

#[test]
fn plane_support_ignores_in_plane_origin_and_parameter_frame() {
    let first = SurfaceGeometry::Plane(PlaneSurface::new(
        XYZ::ZERO,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ));
    let same_support = SurfaceGeometry::Plane(PlaneSurface::new(
        XYZ::new(25.0, -13.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(-1.0, 0.0, 0.0),
    ));
    let offset = SurfaceGeometry::Plane(PlaneSurface::new(
        XYZ::new(0.0, 0.0, 0.1),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ));

    assert!(supports_are_coincident(&first, &same_support, 1.0e-6));
    assert!(!supports_are_coincident(&first, &offset, 1.0e-6));
}

#[test]
fn sphere_support_ignores_parameter_frame_but_not_radius() {
    let first = SurfaceGeometry::Sphere(SphericalSurface::new(XYZ::new(2.0, 3.0, 4.0), 8.0));
    let same_support = SurfaceGeometry::Sphere(
        SphericalSurface::from_frame(
            XYZ::new(2.0, 3.0, 4.0),
            8.0,
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
        )
        .expect("球面参数标架应有效"),
    );
    let different_radius =
        SurfaceGeometry::Sphere(SphericalSurface::new(XYZ::new(2.0, 3.0, 4.0), 8.1));

    assert!(supports_are_coincident(&first, &same_support, 1.0e-6));
    assert!(!supports_are_coincident(
        &first,
        &different_radius,
        1.0e-6,
    ));
}
