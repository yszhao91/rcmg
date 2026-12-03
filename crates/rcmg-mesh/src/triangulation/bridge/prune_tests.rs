//! 原孔桥最近可见点的严格距离剪枝；不放宽多边形准入或工作上限。
use super::*;
use crate::{
    CertifiedF32Boundary, MetricBoundary, triangulate_planar_polygon_with_work_and_boundary,
};

fn ring(points: impl IntoIterator<Item = [f64; 2]>) -> Vec<PlanarPolygonVertex<[f64; 2]>> {
    points
        .into_iter()
        .map(|point| PlanarPolygonVertex {
            point,
            payload: point,
        })
        .collect()
}

#[test]
fn strict_hole_bridge_keeps_original_choice_and_payload_for_rotation_and_ties() {
    let outer = ring([[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]]);
    let hole = ring([[-1., -1.], [-1., 1.], [1., 1.], [1., -1.]]);
    for rotation in 0..outer.len() {
        let mut rotated = outer.clone();
        rotated.rotate_left(rotation);
        let strict = bridge_for_test::<CertifiedF32Boundary, _, _>(
            rotated.clone(),
            &hole,
            &[],
            1e-5,
            true,
            &mut |_| Ok::<(), ()>(()),
        )
        .unwrap();
        let legacy =
            bridge_for_test::<MetricBoundary, _, _>(rotated, &hole, &[], 1e-5, false, &mut |_| {
                Ok::<(), ()>(())
            })
            .unwrap();
        assert_eq!(strict, legacy);
    }
}

#[test]
fn rust_six_hundred_line_annulus_and_square_fit_unchanged_shared_work_limit() {
    let outer = ring((0..600).map(|i| {
        let angle = f64::from(i) * core::f64::consts::TAU / 600.;
        [
            f64::from((100. * angle.cos()) as f32),
            f64::from((100. * angle.sin()) as f32),
        ]
    }));
    let square = ring([[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]);
    let options = crate::PolygonTriangulationOptions {
        distance_tolerance: 1e-5,
    };
    let mut total = 0usize;
    let mut work = |amount| {
        total += amount;
        if total <= 1_048_576 {
            Ok(())
        } else {
            Err("original limit")
        }
    };
    let target = triangulate_planar_polygon_with_work_and_boundary::<CertifiedF32Boundary, _, _>(
        &square,
        &[],
        options,
        &mut work,
    )
    .unwrap();
    let annulus = triangulate_planar_polygon_with_work_and_boundary::<CertifiedF32Boundary, _, _>(
        &outer,
        &[square],
        options,
        &mut work,
    )
    .unwrap();
    work(target.len() * annulus.len()).unwrap();
    assert_eq!(target.len(), 2);
    assert_eq!(annulus.len(), 604);
    // 该门复制的仅是消费者明确公开的账本额度，不复制三角化或相交算法。
    assert!(total <= 1_048_576);
}

#[test]
fn strict_distance_checkpoint_propagates_stop_and_preserves_inputs() {
    let outer = ring([[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]]);
    let hole = ring([[-1., -1.], [-1., 1.], [1., 1.], [1., -1.]]);
    let before = (outer.clone(), hole.clone());
    let mut saw_distance = false;
    let result = bridge_for_test::<CertifiedF32Boundary, _, _>(
        outer.clone(),
        &hole,
        &[],
        1e-5,
        true,
        &mut |amount| {
            if amount == 2 {
                saw_distance = true;
                Err("distance stop")
            } else {
                Ok(())
            }
        },
    );
    assert!(saw_distance);
    assert_eq!(result, Err(PolygonWorkError::Stopped("distance stop")));
    assert_eq!((outer, hole), before);
}

#[test]
fn strict_nearest_invisible_candidate_does_not_replace_a_visible_bridge() {
    // P=(3.75,5)到最近(4.125,5)须跨越void缝；(4,1)在缝底，是原可见最优。
    let outer = ring([
        [0., 0.],
        [8., 0.],
        [8., 10.],
        [4.125, 10.],
        [4.125, 5.],
        [4.125, 1.],
        [4., 1.],
        [4., 10.],
        [0., 10.],
    ]);
    let mut hole = ring([[3., 4.5], [3.75, 5.], [3., 5.5]]);
    hole.reverse(); // 私有bridge消费原规范化CW孔，不另改公共域输入。
    let result =
        bridge_for_test::<CertifiedF32Boundary, _, _>(outer, &hole, &[], 1e-5, true, &mut |_| {
            Ok::<(), ()>(())
        })
        .unwrap();
    assert_eq!(result.iter().filter(|v| v.point == [4., 1.]).count(), 2);
    assert_eq!(result.iter().filter(|v| v.point == [4.125, 5.]).count(), 1);
}

#[test]
fn strict_equal_distance_keeps_first_visible_occurrence() {
    let outer = ring([[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]]);
    let mut hole = ring([[-1., -1.], [1., 0.], [-1., 1.]]);
    hole.reverse(); // 保原dyadic几何及唯一右端点，只满足私有入口方向合同。
    let result =
        bridge_for_test::<CertifiedF32Boundary, _, _>(outer, &hole, &[], 1e-5, true, &mut |_| {
            Ok::<(), ()>(())
        })
        .unwrap();
    assert_eq!(result.iter().filter(|v| v.point == [4., -4.]).count(), 2);
    assert_eq!(result.iter().filter(|v| v.point == [4., 4.]).count(), 1);
}
