//! 允许一次Newton校正时，必须核对这一步的实际结果，而不是无条件报预算耗尽。
use super::*;
use rcmg_surface::{PlaneSurface, SphericalSurface};

#[test]
fn final_permitted_correction_is_checked_for_convergence() {
    let sphere = ExactAnalyticSurface::Sphere(SphericalSurface::unit());
    let plane = ExactAnalyticSurface::Plane(PlaneSurface::from_point_normal(
        XYZ::ZERO,
        XYZ::new(0.0, 0.0, 1.0),
    ));
    let options = ExactSurfaceIntersectionTraceOptions {
        correction_iterations: 1,
        ..Default::default()
    };
    let point = correct(
        sphere,
        plane,
        XYZ::new(1.001, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        options,
        false,
    )
    .unwrap();
    assert!((point.length() - 1.0).abs() <= options.geometric_tolerance);
    assert_eq!(point.z, 0.0);
}
