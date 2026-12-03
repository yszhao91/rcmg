//! CDT 路由的独立材料域验收，不要求不同三角化算法输出同一三角序列。
use super::*;
use crate::{
    PolygonTriangulationOptions, PolygonWorkError, triangulate_planar_polygon_with_provenance,
};
use alloc::{vec, vec::Vec};

#[path = "cdt_tests/routing.rs"]
mod routing;
#[path = "cdt_tests/support.rs"]
mod support;
use support::*;

fn accepted(fixture: &Fixture) -> Vec<[usize; 3]> {
    match try_triangulate(&fixture.outer, &fixture.holes, &mut |_| Ok::<(), ()>(())).unwrap() {
        CdtRoute::Accepted(triangles) => triangles,
        CdtRoute::NotApplicable(_) => panic!("正常简单多孔材料域必须进入同一CDT"),
    }
}

#[test]
fn eight_holes_keep_exact_material_area_and_every_oriented_boundary() {
    let fixture = eight_holes();
    let before = fixture.clone();
    let triangles = accepted(&fixture);
    // 130×110 外框；孔为半宽13、17.5及六个2.75的矩形，非圆面积的替代。
    let expected = 130.0 * 110.0 - 4.0 * (13.0 * 13.0 + 17.5 * 17.5 + 6.0 * 2.75 * 2.75);
    assert_eq!(expected, 12_217.5);
    assert_eq!(triangles.len(), 50, "36顶点、8孔、无新点的Euler三角数");
    assert_mesh(&fixture, &triangles, expected);
    assert_eq!(fixture, before);
}

#[test]
fn public_provenance_keeps_ring_segment_and_direction_after_normalization() {
    let mut fixture = eight_holes();
    fixture.outer.reverse();
    for hole in fixture.holes.iter_mut().step_by(2) {
        hole.reverse();
    }
    let triangles = triangulate_planar_polygon_with_provenance(
        &fixture.outer,
        &fixture.holes,
        PolygonTriangulationOptions {
            distance_tolerance: 1e-8,
        },
    )
    .unwrap();
    let indices = triangles.iter().map(|t| t.corners).collect::<Vec<_>>();
    assert_mesh(&fixture, &indices, 12_217.5);
    assert_provenance(&fixture, &triangles);
}

#[test]
fn collinear_positive_short_boundary_segment_is_not_removed() {
    let delta = 1.0 / 1_048_576.0;
    let fixture = Fixture::new(
        vec![[0.0, 0.0], [delta, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]],
        vec![hole_rectangle([4.0, 4.0], 1.0)],
    );
    let triangles = accepted(&fixture);
    assert_mesh(&fixture, &triangles, 60.0);
    let sourced = triangulate_planar_polygon_with_provenance(
        &fixture.outer,
        &fixture.holes,
        PolygonTriangulationOptions {
            distance_tolerance: delta * 0.25,
        },
    )
    .unwrap();
    assert_provenance(&fixture, &sourced);
    assert!(
        triangles.iter().any(|t| t.contains(&0) && t.contains(&1)),
        "原0→1正短边必须仍是材料边界，不能只保总面积"
    );
}

#[test]
fn every_cdt_route_checkpoint_propagates_stop_without_retry() {
    let fixture = one_hole();
    let before = fixture.clone();
    let mut total = 0;
    let complete = try_triangulate(&fixture.outer, &fixture.holes, &mut |_| {
        total += 1;
        Ok::<(), usize>(())
    })
    .unwrap();
    assert!(matches!(complete, CdtRoute::Accepted(_)));
    assert!(total > 0);
    for stop_at in 1..=total {
        let mut calls = 0;
        let result = try_triangulate(&fixture.outer, &fixture.holes, &mut |_| {
            calls += 1;
            assert!(calls <= stop_at, "停止后仍尝试另一条路径");
            if calls == stop_at {
                Err(stop_at)
            } else {
                Ok(())
            }
        });
        assert!(matches!(result, Err(PolygonWorkError::Stopped(value)) if value == stop_at));
        assert_eq!(calls, stop_at);
        assert_eq!(fixture, before);
    }
    eprintln!("cdt-stop-contract checkpoints={total} all_injected=true");
}
