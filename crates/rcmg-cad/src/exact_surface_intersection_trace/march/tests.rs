//! 单位球与平面的解析圆作为独立oracle，检验跨步返回与反向接近。
use super::*;
use rcmg_surface::{PlaneSurface, SphericalSurface};

fn surfaces() -> (ExactAnalyticSurface, ExactAnalyticSurface) {
    (
        ExactAnalyticSurface::Sphere(SphericalSurface::unit()),
        ExactAnalyticSurface::Plane(PlaneSurface::from_point_normal(
            XYZ::ZERO,
            XYZ::new(0.0, 0.0, 1.0),
        )),
    )
}

fn point(angle: f32) -> XYZ<f32> {
    XYZ::new(angle.cos(), angle.sin(), 0.0)
}

fn direction(angle: f32) -> XYZ<f32> {
    XYZ::new(-angle.sin(), angle.cos(), 0.0)
}

#[test]
fn return_segment_detects_a_seed_between_two_distant_samples() {
    let (first, second) = surfaces();
    let seed = point(0.0);
    let initial = direction(0.0);
    let segment = [point(-0.02), point(0.03)];
    let options = ExactSurfaceIntersectionTraceOptions::default();
    assert!(
        segment
            .iter()
            .all(|p| (*p - seed).length() > options.closure_tolerance)
    );
    assert!(
        closes_loop(
            first,
            second,
            seed,
            initial,
            segment,
            [direction(-0.02), direction(0.03)],
            options
        )
        .unwrap()
    );
}

#[test]
fn opposite_side_half_circle_does_not_close_at_the_start_plane() {
    let (first, second) = surfaces();
    let a = core::f32::consts::PI - 0.02;
    let b = core::f32::consts::PI + 0.03;
    assert!(
        !closes_loop(
            first,
            second,
            point(0.0),
            direction(0.0),
            [point(a), point(b)],
            [direction(a), direction(b)],
            ExactSurfaceIntersectionTraceOptions::default()
        )
        .unwrap()
    );
}

#[test]
fn reverse_direction_at_the_seed_is_not_a_closed_oriented_trace() {
    let (first, second) = surfaces();
    let seed = point(0.0);
    let initial = direction(0.0);
    assert!(
        !closes_loop(
            first,
            second,
            seed,
            initial,
            [point(-0.02), seed],
            [-direction(-0.02), -initial],
            ExactSurfaceIntersectionTraceOptions::default()
        )
        .unwrap()
    );
}
