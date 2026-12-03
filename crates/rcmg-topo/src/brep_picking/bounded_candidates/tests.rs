//! 高元素数小视域不受全表数量上限；稳定dense身份与原完整覆盖资格保持。
use super::*;
use crate::{BRepPickGeometry, BRepPickOptions, BRepPickSceneIndex};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
fn index(n: usize) -> BRepPickIndex {
    let vertices = (0..n)
        .map(|i| XYZ::new(i as f32 * 4., 0., 0.))
        .collect::<Vec<_>>();
    let edges = vertices
        .iter()
        .map(|p| vec![*p, *p + XYZ::new(1., 0., 0.)])
        .collect();
    BRepPickIndex::build_from_geometry(
        BRepPickGeometry {
            vertices,
            edge_polylines: edges,
            face_triangles: vec![],
        },
        BRepPickOptions {
            maximum_edge_tolerance: 0.,
            maximum_vertex_tolerance: 0.,
            ..Default::default()
        },
    )
    .unwrap()
}
#[test]
fn edge_vertex_candidates_cover_true_points_at_1_100_1000_and_above_old_full_budget() {
    for n in [1, 100, 1000, 20_000] {
        let index = index(n);
        let q = AABB::new(XYZ::ZERO, XYZ::new(1., 0., 0.));
        let mut budget = SpatialQueryBudget::new(512, 64);
        let actual = index
            .query_edge_vertex_candidates_budgeted(&q, [n, n, 0], &mut budget)
            .unwrap();
        assert!(actual.contains(&BRepPickElement::Vertex(VertexId(0))));
        assert!(actual.contains(&BRepPickElement::Edge(EdgeId(0))));
        for item in &actual {
            assert!(!matches!(item, BRepPickElement::Face(_)));
        }
        if n == 20_000 {
            assert!(index.query_aabb_candidates(&q, [n, n, 0], 16_384).is_err());
        }
    }
}
#[test]
fn partial_coverage_and_exhaustion_are_errors_not_empty_hits() {
    let index = index(1000);
    let q = AABB::new(XYZ::ZERO, XYZ::new(1., 0., 0.));
    let mut budget = SpatialQueryBudget::new(512, 64);
    assert!(matches!(
        index.query_edge_vertex_candidates_budgeted(&q, [1000, 999, 0], &mut budget),
        Err(BRepPickError::InvalidInput(_))
    ));
    assert_eq!((budget.nodes_used(), budget.candidates_used()), (0, 0));
    assert!(matches!(
        index.query_edge_vertex_candidates_budgeted(
            &q,
            [1000, 1000, 0],
            &mut SpatialQueryBudget::new(0, 64)
        ),
        Err(BRepPickError::Spatial(_))
    ));
    let outside = AABB::new(XYZ::new(-3., 0., 0.), XYZ::new(-2., 0., 0.));
    assert!(
        index
            .query_edge_vertex_candidates_budgeted(
                &outside,
                [1000, 1000, 0],
                &mut SpatialQueryBudget::new(2, 0)
            )
            .unwrap()
            .is_empty()
    );
}
#[test]
fn scene_tlas_uses_actual_work_not_item_count_and_empty_still_validates_query() {
    let items = (0..1000).map(|id| {
        let x = id as f32 * 4.;
        (id, AABB::new(XYZ::new(x, 0., 0.), XYZ::new(x + 1., 1., 1.)))
    });
    let scene = BRepPickSceneIndex::build(items).unwrap();
    let mut budget = SpatialQueryBudget::new(256, 32);
    assert!(
        scene
            .query_aabb_budgeted(&AABB::new(XYZ::ZERO, XYZ::new(1., 1., 1.)), &mut budget)
            .unwrap()
            .contains(&0)
    );
    assert!(budget.candidates_used() < 1000);
    assert!(budget.nodes_used() < 1000);
    let empty = BRepPickSceneIndex::<usize>::build([]).unwrap();
    assert!(
        empty
            .query_aabb_budgeted(&AABB::EMPTY, &mut SpatialQueryBudget::new(0, 0))
            .is_err()
    );
}
