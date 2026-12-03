//! 原真实公开内核的输出、累计与停止传播，不复制耳切或谓词。
#[path = "support/polygon_work.rs"]
mod support;

use rcmg_mesh::{
    PolygonTriangulationError, PolygonWorkError, triangulate_planar_polygon,
    triangulate_planar_polygon_with_work,
};
use support::{area, cases, options};

#[derive(Debug, PartialEq, Eq)]
struct Stop(usize);

#[test]
fn polygon_work_normal_outputs_equal_legacy_and_independent_area() {
    for (outer, holes, points, expected) in cases() {
        let legacy = triangulate_planar_polygon(&outer, &holes, options()).unwrap();
        let mut used = 0usize;
        let controlled =
            triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut |n| {
                used = used.checked_add(n).unwrap();
                Ok::<(), Stop>(())
            })
            .unwrap();
        assert_eq!(controlled, legacy);
        assert!(used > 0);
        assert!((area(&controlled, &points) - expected).abs() < 1.0e-12);
    }
}

#[test]
fn polygon_work_zero_budget_stops_once_before_kernel() {
    let (outer, holes, _, _) = cases().remove(0);
    let mut calls = 0;
    let result = triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut |amount| {
        calls += 1;
        assert!(amount > 0);
        Err(Stop(0))
    });
    assert_eq!(result, Err(PolygonWorkError::Stopped(Stop(0))));
    assert_eq!(calls, 1);
}

#[test]
fn polygon_work_exact_budget_succeeds_and_one_less_preserves_stop_cause() {
    let (outer, holes, _, _) = cases().remove(1);
    let mut total = 0usize;
    triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut |n| {
        total += n;
        Ok::<(), Stop>(())
    })
    .unwrap();
    for limit in [total, total - 1] {
        let mut used = 0;
        let result = triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut |n| {
            if n > limit - used {
                return Err(Stop(limit));
            }
            used += n;
            Ok(())
        });
        if limit == total {
            assert!(result.is_ok());
            assert_eq!(used, total);
        } else {
            assert_eq!(result, Err(PolygonWorkError::Stopped(Stop(limit))));
            assert!(used <= limit);
        }
    }
}

#[test]
fn polygon_work_same_borrowed_counter_is_not_reset_between_requests() {
    let (outer, holes, _, _) = cases().remove(0);
    let mut total = 0;
    triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut |n| {
        total += n;
        Ok::<(), Stop>(())
    })
    .unwrap();
    let limit = 2 * total - 1;
    let mut used = 0;
    let (first, second) = {
        let mut work = |n| {
            if n > limit - used {
                return Err(Stop(limit));
            }
            used += n;
            Ok(())
        };
        (
            triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut work),
            triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut work),
        )
    };
    assert!(first.is_ok());
    assert_eq!(second, Err(PolygonWorkError::Stopped(Stop(limit))));
    assert!(used >= total);
}

#[test]
fn polygon_work_every_square_checkpoint_propagates_non_clone_stop_without_retry() {
    let (outer, holes, _, _) = cases().remove(1);
    let mut count = 0;
    triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut |_| {
        count += 1;
        Ok::<(), Stop>(())
    })
    .unwrap();
    for stop_at in 0..count {
        let mut calls = 0;
        let result = triangulate_planar_polygon_with_work(&outer, &holes, options(), &mut |_| {
            let current = calls;
            calls += 1;
            if current == stop_at {
                Err(Stop(stop_at))
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err(PolygonWorkError::Stopped(Stop(stop_at))));
        assert_eq!(calls, stop_at + 1);
    }
}

#[test]
fn polygon_work_native_error_classification_kept_with_successful_callback() {
    let (mut outer, holes, _, _) = cases().remove(0);
    outer[1].point[0] = f64::INFINITY;
    let controlled =
        triangulate_planar_polygon_with_work(
            &outer,
            &holes,
            options(),
            &mut |_| Ok::<(), Stop>(()),
        );
    assert_eq!(
        triangulate_planar_polygon(&outer, &holes, options()),
        Err(PolygonTriangulationError::NonFiniteInput)
    );
    assert_eq!(
        controlled,
        Err(PolygonWorkError::Geometry(
            PolygonTriangulationError::NonFiniteInput
        ))
    );
    outer[1].point = [f64::from_bits(0x7fe0_0000_0000_0000), 0.0];
    outer[2].point = [0.0, 1.0];
    assert_eq!(
        triangulate_planar_polygon_with_work(
            &outer,
            &holes,
            options(),
            &mut |_| Ok::<(), Stop>(())
        ),
        Err(PolygonWorkError::Geometry(
            PolygonTriangulationError::NumericalFailure
        ))
    );
}
