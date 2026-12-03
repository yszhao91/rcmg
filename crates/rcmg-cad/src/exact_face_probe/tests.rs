use super::roundoff_degenerate_polygon;

#[test]
fn one_ulp_collapsed_fragment_is_zero_measure() {
    let points = [
        [0.0, 1.0],
        [0.092657425, 1.0000001],
        [0.07450907, 1.0],
        [0.07432561, 1.0],
    ];

    assert!(roundoff_degenerate_polygon(&points));
}

#[test]
fn representable_narrow_fragment_keeps_material_area() {
    let points = [[13.0, -1.0], [13.0001, -1.0], [13.0001, 0.0], [13.0, 0.0]];

    assert!(!roundoff_degenerate_polygon(&points));
}
