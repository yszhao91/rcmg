//! CAD 消费共享环面根，保持原生 UV/法线和预算错误。

use rcmg_cad::{
    ExactRay3, ExactRaySurfaceError, ExactRaySurfaceOptions, intersect_ray_analytic_surface,
};
use rcmg_core::XYZ;
use rcmg_surface::ToroidalSurface;
use rcmg_topo::SurfaceGeometry;

#[test]
fn cad_keeps_four_torus_roots_and_recovers_native_parameters() {
    let torus = ToroidalSurface::new(XYZ::ZERO, XYZ::Y, 2.0, 0.5);
    let ray = ExactRay3::new(XYZ::new(3.0, 0.0, 0.0), -XYZ::X).unwrap();
    let hits = intersect_ray_analytic_surface(
        ray,
        &SurfaceGeometry::Torus(torus),
        ExactRaySurfaceOptions::default(),
    )
    .unwrap();
    assert_eq!(hits.len(), 4);
    for (hit, expected) in hits.into_iter().zip([0.5, 1.5, 4.5, 5.5]) {
        assert!((hit.parameter - expected).abs() < 1e-5);
        assert!((torus.evaluate(hit.uv[0], hit.uv[1]) - hit.point).length() < 2e-6);
        assert!((hit.normal.length() - 1.0).abs() < 1e-6);
    }
}

#[test]
fn cad_does_not_return_coarse_roots_when_budget_is_exhausted() {
    let torus = SurfaceGeometry::Torus(ToroidalSurface::new(XYZ::ZERO, XYZ::Y, 2.0, 0.5));
    let ray = ExactRay3::new(XYZ::new(3.0, 0.0, 0.0), -XYZ::X).unwrap();
    assert_eq!(
        intersect_ray_analytic_surface(
            ray,
            &torus,
            ExactRaySurfaceOptions {
                max_root_iterations: 1,
                ..Default::default()
            }
        ),
        Err(ExactRaySurfaceError::RootIsolation)
    );
}
