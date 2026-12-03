use super::*;

const SQUARE: [Point; 4] = [[0., 0.], [2., 0.], [2., 2.], [0., 2.]];

#[test]
fn convex_clip_preserves_vertices_and_strict_edge_crossings() {
    let triangle = [[-1., 1.], [3., 1.], [1., 3.]];
    let points = convex_intersection_vertices(&SQUARE, &triangle).unwrap();
    assert_eq!(points.len(), 4);
    for expected in [[0., 1.], [2., 1.], [2., 2.], [0., 2.]] {
        assert!(points.contains(&expected), "{points:?}");
    }
    let mut reversed = triangle;
    reversed.reverse();
    let reversed = convex_intersection_vertices(&reversed, &SQUARE).unwrap();
    assert_eq!(reversed.len(), points.len());
    assert!(points.iter().all(|p| reversed.contains(p)));
}

#[test]
fn convex_clip_separates_touching_and_a_one_ulp_wide_overlap() {
    for triangle in [
        [[2., 0.], [3., 1.], [2., 2.]],
        [[2., 2.], [3., 2.], [2., 3.]],
    ] {
        assert!(
            convex_intersection_vertices(&SQUARE, &triangle)
                .unwrap()
                .is_empty()
        );
    }
    let x = 2.0_f64.next_down();
    let thin = [[x, 0.], [3., 0.], [3., 2.], [x, 2.]];
    let points = convex_intersection_vertices(&SQUARE, &thin).unwrap();
    for expected in [[x, 0.], [x, 2.], [2., 0.], [2., 2.]] {
        assert!(points.contains(&expected));
    }
}

#[test]
fn convex_clip_rejects_invalid_rings_and_unverifiable_scales() {
    for bad in [
        vec![[0., 0.], [1., 1.]],
        vec![[0., 0.], [0., 0.], [1., 1.]],
        vec![[0., 0.], [2., 0.], [1., 1.], [2., 2.], [0., 2.]],
    ] {
        assert_eq!(
            convex_intersection_vertices(&bad, &SQUARE),
            Err(ConvexClipError::InvalidPolygon)
        );
    }
    for bad in [
        [[f64::NAN, 0.], [2., 0.], [2., 2.]],
        [[f64::MAX, 0.], [0., f64::from_bits(1)], [0., 0.]],
    ] {
        assert!(matches!(
            convex_intersection_vertices(&bad, &SQUARE),
            Err(ConvexClipError::Predicate(_))
        ));
    }
}

#[test]
fn strict_crossing_rounding_to_original_corner_is_rejected() {
    // 下边上的交点位于 2 与其前驱的精确中点；binary64 会把它舍入至原角 (2,0)。
    let triangle = [[2., -1.], [2.0_f64.next_down(), 1.], [0.5, 1.]];
    assert_eq!(
        convex_intersection_vertices(&SQUARE, &triangle),
        Err(ConvexClipError::UnrepresentableIntersection)
    );
}

#[test]
fn box_broad_phase_respects_winding_and_boundary_contact() {
    let mut ring = SQUARE;
    for _ in 0..2 {
        let region = ConvexClipRegion::new(&ring).unwrap();
        assert_eq!(
            region.classify_box([0., 0.], [2., 2.]).unwrap(),
            ConvexBoxClass::Inside
        );
        assert_eq!(
            region.classify_box([2., 0.], [3., 1.]).unwrap(),
            ConvexBoxClass::Outside
        );
        assert_eq!(
            region.classify_box([1., 1.], [3., 3.]).unwrap(),
            ConvexBoxClass::Candidate
        );
        ring.reverse();
    }
}
