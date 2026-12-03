//! 手算矩形/孔域oracle，边界接触与正面积交叠分别断言。
use super::*;
use alloc::{vec, vec::Vec};

fn rectangle(x: f32, y: f32, width: f32, height: f32) -> Vec<[f32; 2]> {
    vec![
        [x, y],
        [x + width, y],
        [x + width, y + height],
        [x, y + height],
    ]
}
fn domain(outer: Vec<[f32; 2]>, holes: Vec<Vec<[f32; 2]>>) -> TessellatedParameterFace {
    TessellatedParameterFace::new(outer, holes, 1.0e-5)
}

#[test]
fn interior_overlap_distinguishes_shared_edge_corner_crossing_containment_and_identical_regions() {
    let square = domain(rectangle(0., 0., 4., 4.), vec![]);
    for (other, expected) in [
        (rectangle(4., 0., 2., 2.), false),
        (rectangle(4., 4., 2., 2.), false),
        (rectangle(2., 2., 4., 4.), true),
        (rectangle(1., 1., 1., 1.), true),
        (rectangle(-1., -1., 6., 6.), true),
        (rectangle(0., 0., 4., 4.), true),
        (rectangle(5., 5., 1., 1.), false),
    ] {
        let other = domain(other, vec![]);
        assert_eq!(square.interiors_overlap(&other), Ok(expected));
        assert_eq!(other.interiors_overlap(&square), Ok(expected));
    }
}
#[test]
fn interior_overlap_respects_holes_and_complementary_imprint_domains() {
    let outside = domain(rectangle(0., 0., 4., 4.), vec![rectangle(1., 1., 2., 2.)]);
    let patch = domain(rectangle(1., 1., 2., 2.), vec![]);
    assert_eq!(outside.interiors_overlap(&patch), Ok(false));
    let inside_hole = domain(rectangle(1.5, 1.5, 0.5, 0.5), vec![]);
    assert_eq!(outside.interiors_overlap(&inside_hole), Ok(false));
    let crosses_hole = domain(rectangle(0.5, 1.5, 1., 1.), vec![]);
    assert_eq!(outside.interiors_overlap(&crosses_hole), Ok(true));
}
#[test]
fn interior_overlap_refuses_nonfinite_and_unrepresentable_regions() {
    let valid = domain(rectangle(0., 0., 1., 1.), vec![]);
    let invalid = domain(rectangle(f32::NAN, 0., 1., 1.), vec![]);
    assert_eq!(
        valid.interiors_overlap(&invalid),
        Err(ParameterInteriorOverlapError::InvalidInput)
    );
    let collapsed = domain(vec![[0., 0.], [0., 0.], [0., 0.]], vec![]);
    assert_eq!(
        valid.interiors_overlap(&collapsed),
        Err(ParameterInteriorOverlapError::Indeterminate)
    );
}
