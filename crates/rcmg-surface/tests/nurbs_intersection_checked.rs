//! 有理曲面和非单位节点域通过真实NURBS解析导数适配。
use rcmg_core::XYZ;
use rcmg_surface::{NurbsSurface, intersection::*, operations::intersect_surfaces_checked};

fn quarter_cylinder() -> NurbsSurface {
    let w = std::f32::consts::FRAC_1_SQRT_2;
    NurbsSurface::new_with_weights(
        vec![
            vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 2.0)],
            vec![XYZ::new(1.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 2.0)],
            vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 1.0, 2.0)],
        ],
        vec![vec![1.0; 2], vec![w; 2], vec![1.0; 2]],
        vec![2.0, 2.0, 2.0, 5.0, 5.0, 5.0],
        vec![10.0, 10.0, 14.0, 14.0],
        2,
        1,
    )
}
fn plane() -> NurbsSurface {
    NurbsSurface::new(
        vec![
            vec![XYZ::new(-0.5, -0.5, 0.7), XYZ::new(-0.5, 1.5, 0.7)],
            vec![XYZ::new(1.5, -0.5, 0.7), XYZ::new(1.5, 1.5, 0.7)],
        ],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        1,
    )
}
#[test]
fn rational_cylinder_plane_has_real_ordered_quarter_circle_on_native_domains() {
    let a = quarter_cylinder();
    let b = plane();
    let mut o = SurfaceSearchOptions::new(1e-5);
    o.seed_budget = 8;
    o.step_length = Some(0.07);
    o.points_per_direction = 32;
    let report = intersect_surfaces_checked(&a, &b, o).unwrap();
    assert!(!report.globally_complete);
    assert!(!report.branches.is_empty());
    for branch in report.branches {
        assert_eq!(branch.start, SurfaceTraceTermination::ParameterBoundary);
        assert_eq!(branch.end, SurfaceTraceTermination::ParameterBoundary);
        let data = branch.intersection;
        assert!(data.points.len() > 12);
        let start = data.params1.first().unwrap().0;
        let end = data.params1.last().unwrap().0;
        assert_eq!(start.min(end), 2.0);
        assert_eq!(start.max(end), 5.0);
        for ((p, uv), other) in data.points.iter().zip(&data.params1).zip(&data.params2) {
            assert!((p.x * p.x + p.y * p.y - 1.0).abs() < 3e-5);
            assert!((p.z - 0.7).abs() < 1e-5);
            assert!((2.0..=5.0).contains(&uv.0) && (10.0..=14.0).contains(&uv.1));
            assert!((a.evaluate(uv.0, uv.1) - *p).length() < 1e-5);
            assert!((b.evaluate(other.0, other.1) - *p).length() < 1e-5);
        }
        assert!(
            data.params1
                .windows(2)
                .all(|w| (w[1].0 - w[0].0) * (end - start) > 0.0)
        );
    }
}
#[test]
fn malformed_nurbs_and_nonpositive_weights_are_explicit_errors() {
    let plane = plane();
    let original = quarter_cylinder();
    let mut bad = original.clone();
    bad.weights[0][0] = 0.0;
    assert!(intersect_surfaces_checked(&bad, &plane, SurfaceSearchOptions::new(1e-5)).is_err());
    bad = original.clone();
    bad.control_points[1].pop();
    assert!(NurbsIntersectionSurface::new(&bad).is_err());
    bad = original.clone();
    bad.u_knots[3] = 1.0;
    assert!(NurbsIntersectionSurface::new(&bad).is_err());
    bad = original.clone();
    bad.u_knots.fill(2.0);
    assert!(NurbsIntersectionSurface::new(&bad).is_err());
    bad = original;
    bad.control_points[0][0].x = f32::NAN;
    assert!(NurbsIntersectionSurface::new(&bad).is_err());
}
