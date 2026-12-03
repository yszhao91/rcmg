//! 额外边界与独立闭式 oracle；失败种子和精确种子必须遵守同一准入。
use super::*;
use core::cell::Cell;

#[test]
fn coplanar_ray_is_not_an_isolated_intersection_even_at_exact_seed() {
    let plane = PlaneSurface::<f64>::xy();
    for uv in [(0.25, 0.25), (0.8, 0.7)] {
        assert_eq!(
            refine_ray_surface_intersection(
                XYZ::new(0.25, 0.25, 0.0),
                XYZ::X,
                &plane,
                uv,
                1e-10,
                32
            )
            .unwrap_err(),
            IntersectionError::SingularJacobian
        );
    }
}
struct Parabola;
impl Curve<f64> for Parabola {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        XYZ::new(0.5, 0.5, t * t - 0.25)
    }
    fn derivative(&self, t: f64) -> XYZ<f64> {
        XYZ::Z * (2.0 * t)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        self.derivative(t).normalize()
    }
    fn parameter_range(&self) -> (f64, f64) {
        (-1.0, 1.0)
    }
}
#[test]
fn crossing_branches_at_same_xyz_keep_distinct_curve_parameters() {
    let hits = curve_surface_intersection(&Parabola, &PlaneSurface::xy(), 1e-10);
    assert_eq!(hits.len(), 2);
    assert!((hits[0].curve_param + 0.5).abs() < 1e-9);
    assert!((hits[1].curve_param - 0.5).abs() < 1e-9);
}
struct TangentCurve;
impl Curve<f64> for TangentCurve {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        XYZ::new(t, 0.5, (t - 0.5) * (t - 0.5))
    }
    fn derivative(&self, t: f64) -> XYZ<f64> {
        XYZ::new(1.0, 0.0, 2.0 * (t - 0.5))
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        self.derivative(t).normalize()
    }
    fn parameter_range(&self) -> (f64, f64) {
        (0.0, 1.0)
    }
}
#[test]
fn tangent_exact_seed_reports_singular_instead_of_success() {
    assert_eq!(
        refine_curve_surface_intersection(
            &TangentCurve,
            &PlaneSurface::xy(),
            (0.5, 0.5, 0.5),
            1e-10,
            32
        )
        .unwrap_err(),
        IntersectionError::SingularJacobian
    );
}
struct WidePlane;
impl Surface<f64> for WidePlane {
    fn evaluate(&self, u: f64, v: f64) -> XYZ<f64> {
        XYZ::new(u, v, 0.3)
    }
    fn normal(&self, _: f64, _: f64) -> XYZ<f64> {
        XYZ::Z
    }
    fn derivative_u(&self, _: f64, _: f64) -> XYZ<f64> {
        XYZ::X
    }
    fn derivative_v(&self, _: f64, _: f64) -> XYZ<f64> {
        XYZ::Y
    }
    fn parameter_range(&self) -> ((f64, f64), (f64, f64)) {
        ((-2.0, 2.0), (-2.0, 2.0))
    }
}
#[test]
fn sphere_plane_trace_follows_analytic_circle_with_two_surface_residuals() {
    let sphere = SphericalSurface::<f64>::unit();
    let radius = (1.0 - 0.09_f64).sqrt();
    let seed = SurfaceIntersectionSeed {
        // 球面与+Z平面的叉积沿经度减小；从2rad起步避免本用例触及0rad参数缝。
        surface1: (2.0, 0.3_f64.asin()),
        surface2: (radius * 2.0_f64.cos(), radius * 2.0_f64.sin()),
    };
    let report = trace_surface_intersection(&sphere, &WidePlane, seed, 1e-10, 0.025, 16).unwrap();
    assert_eq!(report.termination, SurfaceTraceTermination::PointBudget);
    assert_eq!(report.intersection.points.len(), 16);
    for (p, uv) in report
        .intersection
        .points
        .iter()
        .zip(&report.intersection.params1)
    {
        assert!((p.z - 0.3).abs() < 1e-10);
        assert!((p.x * p.x + p.y * p.y - 0.91).abs() < 1e-9);
        assert!((sphere.evaluate(uv.0, uv.1) - *p).length() < 1e-10);
    }
    assert!((report.intersection.points[15] - report.intersection.points[0]).length() > 0.3);
}
struct CountedPlane(Cell<usize>);
impl Surface<f32> for CountedPlane {
    fn evaluate(&self, u: f32, v: f32) -> XYZ<f32> {
        self.0.set(self.0.get() + 1);
        XYZ::new(u, v, 0.0)
    }
    fn normal(&self, _: f32, _: f32) -> XYZ<f32> {
        XYZ::Z
    }
    fn derivative_u(&self, _: f32, _: f32) -> XYZ<f32> {
        XYZ::X
    }
    fn derivative_v(&self, _: f32, _: f32) -> XYZ<f32> {
        XYZ::Y
    }
}
#[test]
fn regular_plane_search_reuses_sampled_surface_grid() {
    let plane = CountedPlane(Cell::new(0));
    let line = Line {
        start: XYZ::new(0.371, 0.293, -1.0),
        end: XYZ::new(0.371, 0.293, 1.0),
    };
    assert_eq!(curve_surface_intersection(&line, &plane, 1e-5).len(), 1);
    // 工作量上限不是耗时断言；旧实现固定网格求值至少100*100次。
    assert!(plane.0.get() < 250, "surface evaluations={}", plane.0.get());
}
