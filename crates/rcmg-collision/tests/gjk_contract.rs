//! 解析 oracle、退化/尺度与未决合同；不由另一份 GJK 给 GJK 背书。
use rcmg_collision::{GJK, GjkError, GjkOptions, GjkStatus, GjkStopReason, SupportFunction};
use rcmg_core::XYZ;
use rcmg_geometry::{AABB, Point3, Sphere};
use std::cell::Cell;

fn query<A: SupportFunction, B: SupportFunction>(a: &A, b: &B, tolerance: f64) -> GjkStatus {
    GJK::query(
        a,
        b,
        GjkOptions {
            tolerance_m: tolerance,
            maximum_iterations: 128,
        },
    )
    .unwrap()
    .status
}

#[test]
fn analytic_spheres_all_directions_scales_and_large_translation() {
    for scale in [1e-30_f32, 1e-6, 1., 1e6, 1e30] {
        for offset in [0., scale * 1024.] {
            for i in 0..96 {
                let angle = f64::from(i) * 0.739;
                let delta = XYZ::new(
                    angle.cos() as f32,
                    angle.sin() as f32,
                    (angle * 1.37).cos() as f32,
                );
                for ratio in [0.25, 1.5, 2.5, 5.] {
                    let a = Sphere::new(Point3::new(offset, -offset, offset), scale);
                    let b = Sphere::new(
                        Point3::from_xyz(
                            XYZ::new(a.center.x(), a.center.y(), a.center.z())
                                + delta * (scale * ratio),
                        ),
                        scale * 0.75,
                    );
                    // 以实际 f32 作者位置而非未舍入的理想参数给解析距离。
                    let d = XYZ::new(b.center.x(), b.center.y(), b.center.z());
                    let c = XYZ::new(a.center.x(), a.center.y(), a.center.z());
                    let length = ((f64::from(d.x) - f64::from(c.x)).powi(2)
                        + (f64::from(d.y) - f64::from(c.y)).powi(2)
                        + (f64::from(d.z) - f64::from(c.z)).powi(2))
                    .sqrt();
                    let gap = (length - f64::from(a.radius) - f64::from(b.radius)).max(0.);
                    let tolerance = f64::from(scale) * 1e-6;
                    let expected = if gap <= tolerance {
                        GjkStatus::WithinTolerance
                    } else {
                        GjkStatus::Separated
                    };
                    assert_eq!(
                        query(&a, &b, tolerance),
                        expected,
                        "{scale} {offset} {i} {ratio} gap={gap}"
                    );
                    assert_eq!(query(&b, &a, tolerance), expected);
                }
            }
        }
    }
}

#[test]
fn analytic_boxes_cover_point_line_plane_and_tolerance() {
    for half in [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(1., 1., 1.),
    ] {
        for x in [-3., -2., -1., 0., 1., 2., 3.] {
            for y in [-2., 0., 2.] {
                let a = AABB::from_min_max(-half, half);
                let b = AABB::from_min_max(XYZ::new(x, y, -1.), XYZ::new(x + 1., y + 1., 1.));
                let separation = |amin: f32, amax: f32, bmin: f32, bmax: f32| {
                    f64::from((bmin - amax).max(amin - bmax).max(0.))
                };
                let gap = (separation(a.min.x, a.max.x, b.min.x, b.max.x).powi(2)
                    + separation(a.min.y, a.max.y, b.min.y, b.max.y).powi(2))
                .sqrt();
                for tolerance in [1e-9, 0.25, 1.5] {
                    let expected = if gap <= tolerance {
                        GjkStatus::WithinTolerance
                    } else {
                        GjkStatus::Separated
                    };
                    assert_eq!(
                        query(&a, &b, tolerance),
                        expected,
                        "{half:?} {x} {y} {tolerance}"
                    );
                    assert_eq!(query(&b, &a, tolerance), expected);
                }
            }
        }
    }
}

#[test]
fn same_large_center_does_not_erase_small_radius_before_working_subtraction() {
    let a = Sphere::new(Point3::new(1e30, 1e30, 1e30), 1.);
    let b = Sphere::new(Point3::new(1e30, 1e30, 1e30), 0.5);
    assert_eq!(query(&a, &b, 1e-12), GjkStatus::WithinTolerance);
}

#[test]
fn tetrahedral_and_coplanar_convex_hulls_use_real_support_maps() {
    struct Hull(Vec<XYZ<f32>>);
    impl SupportFunction for Hull {
        fn support(&self, d: XYZ<f32>) -> XYZ<f32> {
            *self
                .0
                .iter()
                .max_by(|a, b| a.dot(d).total_cmp(&b.dot(d)))
                .unwrap()
        }
    }
    let tetra = Hull(vec![
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 1., 0.),
        XYZ::new(0., 0., 1.),
        XYZ::new(-1., -1., -1.),
    ]);
    let plane = Hull(vec![
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 1., 0.),
        XYZ::new(-1., -1., 0.),
    ]);
    for p in [
        XYZ::new(0., 0., 0.),
        XYZ::new(0.1, 0.1, 0.1),
        XYZ::new(-0.25, -0.25, -0.25),
    ] {
        let point = Sphere::new(Point3::from_xyz(p), 0.);
        assert_eq!(query(&tetra, &point, 1e-9), GjkStatus::WithinTolerance);
    }
    for p in [XYZ::new(0., 0., 0.), XYZ::new(0.1, 0.1, 0.)] {
        let point = Sphere::new(Point3::from_xyz(p), 0.);
        assert_eq!(query(&plane, &point, 1e-9), GjkStatus::WithinTolerance);
    }
    for p in [
        XYZ::new(2., 0., 0.),
        XYZ::new(0., 0., 2.),
        XYZ::new(-2., -2., -2.),
    ] {
        let point = Sphere::new(Point3::from_xyz(p), 0.);
        assert_eq!(query(&tetra, &point, 1e-9), GjkStatus::Separated);
        assert_eq!(query(&plane, &point, 1e-9), GjkStatus::Separated);
    }
}

#[test]
fn zero_budget_never_calls_support_and_one_query_retains_unknown() {
    struct Count(Cell<usize>);
    impl SupportFunction for Count {
        fn support(&self, _: XYZ<f32>) -> XYZ<f32> {
            self.0.set(self.0.get() + 1);
            XYZ::new(0., 0., 0.)
        }
    }
    let a = Count(Cell::new(0));
    let report = GJK::query(
        &a,
        &a,
        GjkOptions {
            tolerance_m: 0.,
            maximum_iterations: 0,
        },
    )
    .unwrap();
    assert_eq!(
        report.status,
        GjkStatus::Unresolved(GjkStopReason::IterationLimit)
    );
    assert_eq!(report.iterations, 0);
    assert_eq!(a.0.get(), 0);
    assert_eq!(report.upper_distance_m, None);
    let a = Sphere::new(Point3::new(0., 0., 0.), 1.);
    let b = Sphere::new(Point3::new(1., 0., 0.), 1.);
    let report = GJK::query(
        &a,
        &b,
        GjkOptions {
            tolerance_m: 1e-9,
            maximum_iterations: 1,
        },
    )
    .unwrap();
    assert_eq!(
        report.status,
        GjkStatus::Unresolved(GjkStopReason::IterationLimit)
    );
    assert_eq!(report.iterations, 1);
}

#[test]
fn invalid_shape_options_and_support_are_explicit_errors() {
    let valid = Sphere::new(Point3::new(0., 0., 0.), 1.);
    for tolerance in [-1., f64::NAN, f64::INFINITY] {
        assert_eq!(
            GJK::query(
                &valid,
                &valid,
                GjkOptions {
                    tolerance_m: tolerance,
                    ..Default::default()
                }
            ),
            Err(GjkError::InvalidTolerance)
        );
    }
    let invalid = Sphere::new(Point3::new(0., 0., 0.), -1.);
    assert_eq!(
        GJK::query(&valid, &invalid, GjkOptions::default()),
        Err(GjkError::InvalidShape)
    );
    let inverted = AABB::from_min_max(XYZ::new(1., 0., 0.), XYZ::new(-1., 1., 1.));
    // AABB 的构造入口可能正规化；直接写原数据字段制造非法输入。
    let mut inverted = inverted;
    inverted.min.x = 2.;
    inverted.max.x = -2.;
    assert_eq!(
        GJK::query(&valid, &inverted, GjkOptions::default()),
        Err(GjkError::InvalidShape)
    );
    struct Bad;
    impl SupportFunction for Bad {
        fn support(&self, _: XYZ<f32>) -> XYZ<f32> {
            XYZ::new(f32::NAN, 0., 0.)
        }
    }
    assert_eq!(
        GJK::query(&valid, &Bad, GjkOptions::default()),
        Err(GjkError::NonFiniteSupport)
    );
}
