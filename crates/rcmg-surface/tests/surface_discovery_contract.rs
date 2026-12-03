//! 独立解析oracle：非单位原生域、曲线边界、周期缝和未认证状态。
use rcmg_core::XYZ;
use rcmg_surface::{SphericalSurface, intersection::*};
use std::cell::Cell;

#[test]
fn native_domain_search_returns_ordered_clipped_segments() {
    let a = FunctionSurface::new(
        |u: f64, v| XYZ::new(3.0, 2.0 * u, v),
        (2.0, 4.0, 10.0, 14.0),
    )
    .unwrap();
    let b = FunctionSurface::new(
        |u: f64, v| XYZ::new(4.0 * u, 6.371, v),
        (0.0, 2.0, 10.0, 14.0),
    )
    .unwrap();
    let mut options = SurfaceSearchOptions::new(1e-9);
    options.resolution = 8;
    options.seed_budget = 8;
    options.step_length = Some(0.2);
    options.points_per_direction = 32;
    let report = discover_surface_intersections(&a, &b, options).unwrap();
    assert!(!report.globally_complete);
    assert!(!report.branches.is_empty());
    for branch in report.branches {
        assert_eq!(branch.start, SurfaceTraceTermination::ParameterBoundary);
        assert_eq!(branch.end, SurfaceTraceTermination::ParameterBoundary);
        let data = branch.intersection;
        assert!(data.points.len() > 10);
        let first = data.points.first().unwrap().z;
        let last = data.points.last().unwrap().z;
        assert!((first.min(last) - 10.0).abs() < 1e-9);
        assert!((first.max(last) - 14.0).abs() < 1e-9);
        for ((p, uv), other) in data.points.iter().zip(&data.params1).zip(&data.params2) {
            assert!((p.x - 3.0).abs() < 1e-9);
            assert!((p.y - 6.371).abs() < 1e-9);
            assert!((2.0..=4.0).contains(&uv.0) && (10.0..=14.0).contains(&uv.1));
            assert!((a.evaluate(uv.0, uv.1) - *p).length() < 1e-9);
            assert!((b.evaluate(other.0, other.1) - *p).length() < 1e-9);
        }
        assert!(
            data.points
                .windows(2)
                .all(|w| (w[1].z - w[0].z) * (last - first) > 0.0)
        );
    }
}
#[test]
fn curved_trace_solves_actual_domain_boundary_in_both_directions() {
    let a = FunctionSurface::new(|u: f64, v| XYZ::new(u, v, 0.0), (-0.5, 0.5, 0.0, 1.0)).unwrap();
    let b = FunctionSurface::new(
        |u: f64, v| XYZ::new(u, 0.25 + u * u, v),
        (-0.5, 0.5, -1.0, 1.0),
    )
    .unwrap();
    let branch = trace_surface_branch(
        &a,
        &b,
        SurfaceIntersectionSeed {
            surface1: (0.0, 0.25),
            surface2: (0.0, 0.0),
        },
        1e-10,
        0.19,
        16,
    )
    .unwrap();
    assert_eq!(branch.start, SurfaceTraceTermination::ParameterBoundary);
    assert_eq!(branch.end, SurfaceTraceTermination::ParameterBoundary);
    let data = branch.intersection;
    let first = data.points.first().unwrap();
    let last = data.points.last().unwrap();
    assert!((first.x.min(last.x) + 0.5).abs() < 1e-10);
    assert!((first.x.max(last.x) - 0.5).abs() < 1e-10);
    for p in &data.points {
        assert!((p.y - 0.25 - p.x * p.x).abs() < 1e-10);
        assert_eq!(p.z, 0.0);
    }
    assert!(
        data.points
            .windows(2)
            .all(|w| (w[1].x - w[0].x) * (last.x - first.x) > 0.0)
    );
}
#[test]
fn sphere_circle_reaches_both_native_seam_endpoints_without_unordered_join() {
    let sphere = SphericalSurface::<f64>::unit();
    let plane =
        FunctionSurface::new(|u: f64, v| XYZ::new(u, v, 0.3), (-2.0, 2.0, -2.0, 2.0)).unwrap();
    let r = (1.0 - 0.09_f64).sqrt();
    let branch = trace_surface_branch(
        &sphere,
        &plane,
        SurfaceIntersectionSeed {
            surface1: (2.0, 0.3_f64.asin()),
            surface2: (r * 2.0_f64.cos(), r * 2.0_f64.sin()),
        },
        1e-9,
        0.05,
        160,
    )
    .unwrap();
    assert_eq!(branch.start, SurfaceTraceTermination::ParameterBoundary);
    assert_eq!(branch.end, SurfaceTraceTermination::ParameterBoundary);
    let data = branch.intersection;
    let start = data.params1.first().unwrap().0;
    let end = data.params1.last().unwrap().0;
    assert!(start.min(end).abs() < 1e-10);
    assert!((start.max(end) - std::f64::consts::TAU).abs() < 1e-10);
    for p in &data.points {
        assert!((p.z - 0.3).abs() < 1e-9);
        assert!((p.length_squared() - 1.0).abs() < 1e-9);
    }
    assert!(
        data.params1
            .windows(2)
            .all(|w| (w[1].0 - w[0].0) * (end - start) > 0.0 && (w[1].0 - w[0].0).abs() < 0.1)
    );
}
#[test]
fn empty_finite_search_preserves_rank_failure_and_does_not_certify_disjoint() {
    for z in [0.0, 2.0] {
        let a =
            FunctionSurface::new(|u: f64, v| XYZ::new(u, v, 0.0), (0.0, 1.0, 0.0, 1.0)).unwrap();
        let b = FunctionSurface::new(|u: f64, v| XYZ::new(u, v, z), (0.0, 1.0, 0.0, 1.0)).unwrap();
        let mut o = SurfaceSearchOptions::new(1e-9);
        o.resolution = 3;
        o.seed_budget = 3;
        let r = discover_surface_intersections(&a, &b, o).unwrap();
        assert!(r.branches.is_empty());
        assert!(!r.globally_complete);
        assert_eq!(r.singular_seeds, 3);
        assert_eq!(r.termination, SurfaceSearchTermination::SeedBudget);
    }
}
#[test]
fn budgets_and_nonfinite_inputs_reject_before_callbacks() {
    let calls = Cell::new(0);
    let a = FunctionSurface::new(
        |u: f64, v| {
            calls.set(calls.get() + 1);
            XYZ::new(u, v, 0.0)
        },
        (0.0, 1.0, 0.0, 1.0),
    )
    .unwrap();
    for tol in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(discover_surface_intersections(&a, &a, SurfaceSearchOptions::new(tol)).is_err());
    }
    let mut o = SurfaceSearchOptions::new(1e-9);
    o.sample_budget = 2;
    assert_eq!(
        discover_surface_intersections(&a, &a, o).unwrap_err(),
        IntersectionError::BudgetExceeded
    );
    o.resolution = usize::MAX;
    assert_eq!(
        discover_surface_intersections(&a, &a, o).unwrap_err(),
        IntersectionError::BudgetExceeded
    );
    assert_eq!(calls.get(), 0);
}
#[test]
fn point_budget_is_not_reported_as_complete_branch() {
    let a = FunctionSurface::new(|u: f64, v| XYZ::new(u, v, 0.0), (0.0, 1.0, 0.0, 1.0)).unwrap();
    let b = FunctionSurface::new(|u: f64, v| XYZ::new(0.5, u, v), (0.0, 1.0, -1.0, 1.0)).unwrap();
    let branch = trace_surface_branch(
        &a,
        &b,
        SurfaceIntersectionSeed {
            surface1: (0.5, 0.5),
            surface2: (0.5, 0.0),
        },
        1e-9,
        0.01,
        2,
    )
    .unwrap();
    assert_eq!(branch.start, SurfaceTraceTermination::PointBudget);
    assert_eq!(branch.end, SurfaceTraceTermination::PointBudget);
    assert_eq!(branch.intersection.points.len(), 3);
}
