//! 独立解析平面真值，不以求交实现反算期望值。
use rcmg_core::XYZ;
use rcmg_curve::Curve;
use rcmg_surface::intersection::{
    Surface, SurfaceIntersectionSeed, curve_surface_intersection, ray_surface_intersection,
    surface_surface_intersection,
};

struct Plane {
    origin: XYZ<f64>,
    u: XYZ<f64>,
    v: XYZ<f64>,
}
impl Surface<f64> for Plane {
    fn evaluate(&self, u: f64, v: f64) -> XYZ<f64> {
        self.origin + self.u * u + self.v * v
    }
    fn normal(&self, _: f64, _: f64) -> XYZ<f64> {
        self.u.cross(self.v).normalize()
    }
    fn derivative_u(&self, _: f64, _: f64) -> XYZ<f64> {
        self.u
    }
    fn derivative_v(&self, _: f64, _: f64) -> XYZ<f64> {
        self.v
    }
}
struct Line;
impl Curve<f64> for Line {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        XYZ::new(0.371, 0.293, t - 2.731)
    }
    fn derivative(&self, _: f64) -> XYZ<f64> {
        XYZ::Z
    }
    fn tangent(&self, _: f64) -> XYZ<f64> {
        XYZ::Z
    }
    fn parameter_range(&self) -> (f64, f64) {
        (2.0, 4.0)
    }
}
#[test]
fn ray_refines_off_grid_hit_and_preserves_non_unit_parameter() {
    let plane = Plane {
        origin: XYZ::new(3.0, 0.0, 0.0),
        u: XYZ::Y * 2.0,
        v: XYZ::Z * 4.0,
    };
    let (point, t, uv) =
        ray_surface_intersection(XYZ::new(0.0, 0.371, 0.293), XYZ::X * 2.0, &plane, 1.0e-9)
            .expect("任意网格内点必须经原曲面精化");
    assert!((point - XYZ::new(3.0, 0.371, 0.293)).length() < 1.0e-9);
    assert!((t - 1.5).abs() < 1.0e-9);
    assert!((uv.0 - 0.1855).abs() < 1.0e-9 && (uv.1 - 0.07325).abs() < 1.0e-9);
}
#[test]
fn curve_solves_native_parameter_between_sampling_points() {
    let plane = Plane {
        origin: XYZ::ZERO,
        u: XYZ::X,
        v: XYZ::Y,
    };
    let hits = curve_surface_intersection(&Line, &plane, 1.0e-9);
    assert_eq!(hits.len(), 1, "唯一孤立交点不能漏掉或重复返回");
    assert!((hits[0].curve_param - 2.731).abs() < 1.0e-9);
    assert!((hits[0].point - XYZ::new(0.371, 0.293, 0.0)).length() < 1.0e-9);
}
#[test]
fn surface_marching_uses_uv_jacobian_for_vertical_tangent() {
    let a = Plane {
        origin: XYZ::ZERO,
        u: XYZ::X,
        v: XYZ::Z * 2.0,
    };
    let b = Plane {
        origin: XYZ::ZERO,
        u: XYZ::Y,
        v: XYZ::Z * 5.0,
    };
    let hit = surface_surface_intersection(
        &a,
        &b,
        SurfaceIntersectionSeed {
            surface1: (0.0, 0.25),
            surface2: (0.0, 0.1),
        },
        1.0e-9,
        8,
    )
    .expect("两非平行平面交线");
    assert_eq!(hit.points.len(), 8);
    for ((p, uv1), uv2) in hit.points.iter().zip(&hit.params1).zip(&hit.params2) {
        assert!((a.evaluate(uv1.0, uv1.1) - *p).length() < 1.0e-9);
        assert!((b.evaluate(uv2.0, uv2.1) - *p).length() < 1.0e-9);
        assert!(p.x.abs() < 1.0e-9 && p.y.abs() < 1.0e-9);
    }
    assert!(
        (hit.points[7] - hit.points[0]).length() > 0.06,
        "不能反复发布同一个点"
    );
}
