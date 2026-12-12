use super::{segment_closest_pair, triangulate_polygon};

const ENDPOINTS: [f64; 12] = [0., 0., 0., 1., 0., 0., 0., 2., 0., 1., 2., 0.];
const TOLERANCE: [f64; 4] = [1e-6, 1e-12, 1e-8, 1e-10];
const RINGS: [f64; 16] = [
    0., 0., 4., 0., 4., 4., 0., 4., 1., 1., 1., 3., 3., 3., 3., 1.,
];

#[test]
fn segment_binding_preserves_distance_certificate_and_rejects_invalid_input() {
    let result = segment_closest_pair(&ENDPOINTS, &TOLERANCE).unwrap();
    assert_eq!(result.len(), 11);
    assert!(result[8] <= 4.0 && result[9] >= 4.0);
    let mut invalid = ENDPOINTS;
    invalid[3] = f64::NAN;
    assert_eq!(
        segment_closest_pair(&invalid, &TOLERANCE).unwrap_err(),
        "SegmentPair.NonFiniteInput"
    );
    assert!(segment_closest_pair(&ENDPOINTS[..9], &TOLERANCE).is_err());
}

#[test]
fn polygon_binding_preserves_hole_and_original_vertex_indices() {
    let indices = triangulate_polygon(&RINGS, &[4, 8], 1e-9, 100_000).unwrap();
    assert_eq!(indices.len(), 24);
    let mut area = 0.0;
    let mut seen = [false; 8];
    for triangle in indices.as_chunks::<3>().0 {
        let points: Vec<_> = triangle
            .iter()
            .map(|&index| {
                seen[index as usize] = true;
                [RINGS[2 * index as usize], RINGS[2 * index as usize + 1]]
            })
            .collect();
        let [a, b, c] = [points[0], points[1], points[2]];
        let signed = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.0;
        assert!(signed > 0.0);
        area += signed;
        let x = (a[0] + b[0] + c[0]) / 3.0;
        let y = (a[1] + b[1] + c[1]) / 3.0;
        assert!(!(x > 1.0 && x < 3.0 && y > 1.0 && y < 3.0));
    }
    assert_eq!(area, 12.0);
    assert!(seen.into_iter().all(|value| value));
}

#[test]
fn polygon_binding_keeps_layout_and_budget_errors() {
    assert_eq!(
        triangulate_polygon(&RINGS, &[8, 4], 1e-9, 100_000).unwrap_err(),
        "InvalidRingLayout"
    );
    assert_eq!(
        triangulate_polygon(&RINGS, &[4, 8], 1e-9, 0).unwrap_err(),
        "WorkBudgetExceeded"
    );
    assert!(triangulate_polygon(&RINGS, &[4, 8], f64::NAN, 100_000).is_err());
}
