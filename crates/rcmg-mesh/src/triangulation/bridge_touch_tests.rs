//! 零桥资格的唯一触点/唯一材料扇区与停止合同，禁止歧义回退。
use super::super::super::{PlanarPolygonVertex, PolygonTriangulationError, PolygonWorkError};
use super::find;
use alloc::vec::Vec;

// find只借用原行，不要求payload可克隆或可比较。
struct Token;
fn ring(points: &[[f64; 2]]) -> Vec<PlanarPolygonVertex<Token>> {
    points
        .iter()
        .copied()
        .map(|point| PlanarPolygonVertex {
            point,
            payload: Token,
        })
        .collect()
}
fn outer() -> Vec<PlanarPolygonVertex<Token>> {
    ring(&[[0., 0.], [0., 2.], [-2., 2.], [-2., 0.]])
}
fn inner() -> Vec<PlanarPolygonVertex<Token>> {
    ring(&[[0., 0.], [-1., 0.5], [-0.5, 1.]])
}
fn rejected(outer: &[[f64; 2]], hole: &[[f64; 2]]) {
    assert_eq!(
        find(&ring(outer), &ring(hole), &mut |_| Ok::<_, ()>(())),
        Err(PolygonWorkError::Geometry(
            PolygonTriangulationError::InvalidPolygon
        ))
    );
}

#[test]
fn different_touch_coordinates_are_not_arbitrarily_joined() {
    rejected(
        &[[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
        &[[-2., -2.], [2., 2.], [1., -1.]],
    );
}
#[test]
fn multiple_qualified_occurrences_at_the_same_point_are_ambiguous() {
    rejected(
        &[
            [0., 0.],
            [0., 2.],
            [-2., 2.],
            [-2., 0.],
            [0., 0.],
            [0., 2.],
            [-2., 2.],
            [-2., 0.],
        ],
        &[[0., 0.], [-1., 0.5], [-0.5, 1.]],
    );
}
#[test]
fn exact_touch_without_a_material_sector_cannot_fall_back_to_a_positive_bridge() {
    rejected(
        &[[0., 0.], [0., 2.], [-2., 2.], [-2., 0.]],
        &[[0., 0.], [1., -0.5], [0.5, -1.]],
    );
}
#[test]
fn no_exact_touch_preserves_the_normal_bridge_decision() {
    let outer = outer();
    let hole = ring(&[[-0.25, 0.25], [-1., 0.5], [-0.5, 1.]]);
    assert_eq!(find(&outer, &hole, &mut |_| Ok::<_, ()>(())), Ok(None));
}

#[derive(Debug, PartialEq, Eq)]
struct Stop(usize);
#[test]
fn unique_touch_scan_and_single_edge_certificate_stop_without_retry() {
    let outer = outer();
    let hole = inner();
    let mut total = 0;
    assert_eq!(
        find(&outer, &hole, &mut |amount| {
            assert!(amount > 0);
            total += 1;
            Ok::<_, Stop>(())
        }),
        Ok(Some((0, 0)))
    );
    for stop in 0..total {
        let mut calls = 0;
        let mut used = 0;
        let mut at_stop = 0;
        let result = find(&outer, &hole, &mut |amount| {
            assert!(amount > 0);
            let current = calls;
            calls += 1;
            if current == stop {
                at_stop = used;
                Err(Stop(stop))
            } else {
                used += amount;
                Ok(())
            }
        });
        assert_eq!(result, Err(PolygonWorkError::Stopped(Stop(stop))));
        assert_eq!(calls, stop + 1);
        assert_eq!(used, at_stop);
    }
}
