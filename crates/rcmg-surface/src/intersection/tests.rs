//! 使用闭式真值和原曲面残差验收，不再允许空结果绕过断言。
use super::*;
use crate::{PlaneSurface, SphericalSurface};
use rcmg_core::XYZ;
use rcmg_curve::Curve;
mod boundaries;

struct Line {
    start: XYZ<f32>,
    end: XYZ<f32>,
}
impl Curve<f32> for Line {
    fn evaluate(&self, t: f32) -> XYZ<f32> {
        self.start + (self.end - self.start) * t
    }
    fn derivative(&self, _: f32) -> XYZ<f32> {
        self.end - self.start
    }
    fn tangent(&self, _: f32) -> XYZ<f32> {
        (self.end - self.start).normalize()
    }
    fn parameter_range(&self) -> (f32, f32) {
        (0.0, 1.0)
    }
}
#[test]
fn test_ray_surface_intersection() {
    let sphere = SphericalSurface::unit();
    let origin = XYZ::new(0.0_f32, 0.0, -2.0);
    let (point, t, uv) =
        ray_surface_intersection(origin, XYZ::Z, &sphere, 1e-5).expect("单位球前侧必须命中");
    assert!((t - 1.0).abs() < 1e-5);
    assert!((point - XYZ::new(0.0, 0.0, -1.0)).length() < 1e-5);
    assert!((sphere.evaluate(uv.0, uv.1) - point).length() < 1e-5);
}
#[test]
fn test_curve_surface_intersection() {
    let plane = PlaneSurface::xy();
    let line = Line {
        start: XYZ::new(0.0, 0.0, -1.0),
        end: XYZ::new(0.0, 0.0, 1.0),
    };
    let hits = curve_surface_intersection(&line, &plane, 1e-5);
    assert_eq!(hits.len(), 1);
    assert!((hits[0].curve_param - 0.5).abs() < 1e-5);
    assert!(hits[0].point.length() < 1e-5);
}
#[test]
fn checked_failures_do_not_masquerade_as_misses() {
    let plane = PlaneSurface::<f64>::xy();
    assert_eq!(
        refine_ray_surface_intersection(XYZ::ZERO, XYZ::ZERO, &plane, (0.5, 0.5), 1e-9, 16)
            .unwrap_err(),
        IntersectionError::InvalidInput
    );
    assert_eq!(
        refine_ray_surface_intersection(XYZ::Z, XYZ::X, &plane, (0.5, 0.5), 1e-9, 16).unwrap_err(),
        IntersectionError::SingularJacobian
    );
    assert_eq!(
        refine_ray_surface_intersection(XYZ::Z, XYZ::Z, &plane, (0.5, 0.5), 1e-9, 16).unwrap_err(),
        IntersectionError::NoConvergence
    );
    assert_eq!(
        refine_ray_surface_intersection(XYZ::Z, XYZ::Z, &plane, (-1.0, 0.5), 1e-9, 16).unwrap_err(),
        IntersectionError::OutsideDomain
    );
    assert_eq!(
        refine_ray_surface_intersection(XYZ::Z, XYZ::Z, &plane, (0.5, 0.5), f64::NAN, 16)
            .unwrap_err(),
        IntersectionError::InvalidInput
    );
}
#[test]
fn spherical_ray_returns_nearest_of_two_actual_roots() {
    let sphere = SphericalSurface::<f64>::unit();
    let (p, t, uv) =
        ray_surface_intersection(XYZ::new(0.3, 0.4, -2.0), XYZ::Z * 3.0, &sphere, 1e-10).unwrap();
    let z = -(0.75_f64).sqrt();
    assert!((t - (2.0 + z) / 3.0).abs() < 1e-9);
    assert!((p - XYZ::new(0.3, 0.4, z)).length() < 1e-9);
    assert!((sphere.evaluate(uv.0, uv.1) - p).length() < 1e-10);
}
#[test]
fn trace_reports_point_budget_and_parameter_boundary() {
    let a = PlaneSurface::<f64>::xz();
    let b = PlaneSurface::<f64>::yz();
    let seed = SurfaceIntersectionSeed {
        surface1: (0.0, 0.95),
        surface2: (0.0, 0.95),
    };
    let report = trace_surface_intersection(&a, &b, seed, 1e-10, 0.03, 10).unwrap();
    assert_eq!(
        report.termination,
        SurfaceTraceTermination::ParameterBoundary
    );
    assert!((report.intersection.points.last().unwrap().z - 1.0).abs() < 1e-10);
    let report = trace_surface_intersection(&a, &b, seed, 1e-10, 0.01, 2).unwrap();
    assert_eq!(report.termination, SurfaceTraceTermination::PointBudget);
    assert_eq!(report.intersection.points.len(), 2);
}
