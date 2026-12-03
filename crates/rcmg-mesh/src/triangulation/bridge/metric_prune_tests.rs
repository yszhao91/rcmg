//! Metric复用原孔桥距离剪枝：同一正文全扫描参考、来源次序及数值/取消合同。
use super::*;
use crate::{MetricBoundary, PolygonTriangulationOptions, triangulate_planar_polygon};

type Vertex = PlanarPolygonVertex<usize>;

fn ring(points: impl IntoIterator<Item = [f64; 2]>, first: usize) -> Vec<Vertex> {
    points
        .into_iter()
        .enumerate()
        .map(|(id, point)| Vertex {
            point,
            payload: first + id,
        })
        .collect()
}

fn circle(center: [f64; 2], radius: f64, count: usize, first: usize) -> Vec<Vertex> {
    ring(
        (0..count).map(|i| {
            let angle = i as f64 * core::f64::consts::TAU / count as f64;
            [
                f64::from((center[0] + radius * angle.cos()) as f32),
                f64::from((center[1] + radius * angle.sin()) as f32),
            ]
        }),
        first,
    )
}

fn merge(outer: Vec<Vertex>, holes: &[Vec<Vertex>], prune: bool) -> (Vec<Vertex>, usize) {
    let mut output = outer;
    let mut visits = 0usize;
    for (index, hole) in holes.iter().enumerate() {
        output = bridge_for_test::<MetricBoundary, _, _>(
            output,
            hole,
            &holes[index + 1..],
            1e-6,
            prune,
            &mut |amount| {
                visits += amount;
                Ok::<(), ()>(())
            },
        )
        .unwrap();
    }
    (output, visits)
}

fn area(vertices: &[Vertex]) -> f64 {
    vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .map(|(a, b)| a.point[0] * b.point[1] - a.point[1] * b.point[0])
        .sum::<f64>()
        * 0.5
}

#[test]
fn metric_multihole_translation_scale_preserve_payload_order_and_reduce_work() {
    for scale in [0.25, 1., 16.] {
        for shift in [[0., 0.], [32., -16.]] {
            let mut outer = circle([0., 0.], 10., 96, 0);
            outer.rotate_left(17);
            let mut holes = [5., 0., -5.]
                .into_iter()
                .enumerate()
                .map(|(i, x)| {
                    let mut hole = circle([x, 0.], 0.75, 12, 1000 + 100 * i);
                    hole.reverse();
                    hole
                })
                .collect::<Vec<_>>();
            for vertex in outer.iter_mut().chain(holes.iter_mut().flatten()) {
                vertex.point = core::array::from_fn(|axis| {
                    f64::from((vertex.point[axis] * scale + shift[axis]) as f32)
                });
            }
            let expected_area = area(&outer) + holes.iter().map(|hole| area(hole)).sum::<f64>();
            let (reference, before) = merge(outer.clone(), &holes, false);
            let (actual, after) = merge(outer, &holes, true);
            assert_eq!(
                actual, reference,
                "同一桥核必须保持每个payload及occurrence次序"
            );
            assert!((area(&actual) - expected_area).abs() <= 1e-10 * expected_area.abs());
            assert!(after < before, "实际工作项应下降：{before} -> {after}");
        }
    }
}

#[test]
fn metric_equal_distance_keeps_first_visible_occurrence() {
    let outer = ring([[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]], 0);
    let mut hole = ring([[-1., -1.], [1., 0.], [-1., 1.]], 10);
    hole.reverse();
    let (actual, _) = merge(outer.clone(), core::slice::from_ref(&hole), true);
    let (reference, _) = merge(outer, &[hole], false);
    assert_eq!(actual, reference);
    assert_eq!(
        actual.iter().filter(|vertex| vertex.payload == 1).count(),
        2
    );
    assert_eq!(
        actual.iter().filter(|vertex| vertex.payload == 2).count(),
        1
    );
}

#[test]
fn metric_nearest_invisible_candidate_never_becomes_the_best() {
    let outer = ring(
        [
            [0., 0.],
            [8., 0.],
            [8., 10.],
            [4.125, 10.],
            [4.125, 5.],
            [4.125, 1.],
            [4., 1.],
            [4., 10.],
            [0., 10.],
        ],
        0,
    );
    let mut hole = ring([[3., 4.5], [3.75, 5.], [3., 5.5]], 10);
    hole.reverse();
    let (actual, _) = merge(outer.clone(), core::slice::from_ref(&hole), true);
    let (reference, _) = merge(outer, &[hole], false);
    assert_eq!(actual, reference);
    assert_eq!(
        actual.iter().filter(|vertex| vertex.payload == 6).count(),
        2
    );
    assert_eq!(
        actual.iter().filter(|vertex| vertex.payload == 4).count(),
        1
    );
}

#[test]
fn non_f32_metric_coordinates_keep_original_result_and_work_sequence() {
    let outer = ring([[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]], 0);
    let hole = ring([[-0.1, -0.1], [-0.1, 0.1], [0.1, 0.1], [0.1, -0.1]], 10);
    let run = |prune| {
        let mut work = Vec::new();
        let result = bridge_for_test::<MetricBoundary, _, _>(
            outer.clone(),
            &hole,
            &[],
            1e-6,
            prune,
            &mut |amount| {
                work.push(amount);
                Ok::<(), ()>(())
            },
        );
        (result, work)
    };
    let (actual, work) = run(true);
    let (reference, old_work) = run(false);
    assert_eq!(actual, reference);
    assert!(actual.is_ok());
    assert_eq!(work, old_work, "未获资格不得改变原f64几何/检查点通路");
}

#[test]
fn non_f32_numerical_failure_is_not_hidden_by_distance_pruning() {
    // 同一局部楔包含极小非零位与巨大坐标，公共认证谓词必须拒绝动态范围。
    let outer = ring([[0., 0.], [1e300, 0.], [1e300, 1e300], [0., 1e-300]], 0);
    let hole = ring([[1., 1.], [1., 2.], [2., 2.], [2., 1.]], 10);
    let run = |prune| {
        bridge_for_test::<MetricBoundary, _, _>(outer.clone(), &hole, &[], 1e-6, prune, &mut |_| {
            Ok::<(), ()>(())
        })
    };
    assert_eq!(run(true), run(false));
    assert_eq!(
        run(true),
        Err(PolygonWorkError::Geometry(
            PolygonTriangulationError::NumericalFailure
        ))
    );
}

#[test]
fn metric_distance_checkpoint_propagates_cancel_without_mutating_sources() {
    let outer = ring([[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]], 0);
    let hole = ring([[-1., -1.], [-1., 1.], [1., 1.], [1., -1.]], 10);
    let before = (outer.clone(), hole.clone());
    let mut stopped = false;
    let result = bridge_for_test::<MetricBoundary, _, _>(
        outer.clone(),
        &hole,
        &[],
        1e-6,
        true,
        &mut |amount| {
            if amount == 2 {
                stopped = true;
                Err("cancelled at distance")
            } else {
                Ok(())
            }
        },
    );
    assert!(stopped);
    assert_eq!(
        result,
        Err(PolygonWorkError::Stopped("cancelled at distance"))
    );
    assert_eq!((outer, hole), before);
}

#[test]
fn qualification_includes_midpoint_exponents_and_checked_ring_count() {
    let mut qualification = BridgeNumericQualification::default();
    let maximum = f64::from(f32::MAX);
    let minimum = f64::from(f32::from_bits(1));
    qualification.observe_ring(4);
    qualification.observe_point([maximum, minimum]);
    qualification.observe_point([-maximum, 0.]);
    qualification.include_bridge_copies(1);
    assert!(qualification.permits_distance_pruning());
    let midpoint = [0., minimum * 0.5]; // 此坐标不能转回f32，仍在原谓词保证域内。
    assert_ne!(f64::from(midpoint[1] as f32), midpoint[1]);
    assert!(rcmg_geometry::orient2d_sign([maximum, minimum], [-maximum, 0.], midpoint).is_ok());
    assert!(
        rcmg_geometry::winding_number(
            midpoint,
            [
                [-maximum, 0.],
                [maximum, 0.],
                [maximum, minimum],
                [-maximum, minimum]
            ]
        )
        .is_ok()
    );
    let mut count_overflow = BridgeNumericQualification::default();
    count_overflow.observe_ring(usize::MAX);
    count_overflow.include_bridge_copies(1);
    assert!(!count_overflow.permits_distance_pruning());
    let mut signed_overflow = BridgeNumericQualification::default();
    if let Ok(too_many) = usize::try_from(i64::MAX as u64 + 1) {
        signed_overflow.observe_ring(too_many);
        assert!(!signed_overflow.permits_distance_pruning());
    }
}

#[test]
fn metric_short_edge_rejection_is_not_changed_to_strict_boundary_policy() {
    let outer = ring([[0., 0.], [0.0001, 0.], [1., 1.], [0., 1.]], 0);
    let options = PolygonTriangulationOptions {
        distance_tolerance: 0.001,
    };
    assert_eq!(
        triangulate_planar_polygon(&outer, &[], options),
        Err(PolygonTriangulationError::DegenerateLoop)
    );
}
