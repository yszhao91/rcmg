//! 独立Fraction凸裁剪面积期望；不是以SAT自身生成对照。
use super::*;
type OracleCase = ([[u32; 2]; 3], [[u32; 2]; 3], bool);
#[path = "tests/oracle_a.rs"]
mod oracle_a;
#[path = "tests/oracle_b.rs"]
mod oracle_b;
#[test]
fn open_overlap_matches_independent_fraction_area() {
    for &(a, b, expected) in oracle_a::CASES.iter().chain(oracle_b::CASES) {
        let a = a.map(|p| p.map(f32::from_bits));
        let b = b.map(|p| p.map(f32::from_bits));
        assert_eq!(open_triangles_overlap_f32(a, b), Ok(expected));
        assert_eq!(open_triangles_overlap_f32(b, a), Ok(expected));
    }
}
#[test]
fn nonfinite_and_true_zero_triangle_are_errors() {
    let good = [[0., 0.], [1., 0.], [0., 1.]];
    let zero = [[0., 0.], [1., 0.], [2., 0.]];
    assert_eq!(
        open_triangles_overlap_f32(good, zero),
        Err(OpenTriangleOverlapError::DegenerateTriangle)
    );
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut invalid = good;
        invalid[1][0] = value;
        assert_eq!(
            open_triangles_overlap_f32(good, invalid),
            Err(OpenTriangleOverlapError::Predicate(
                PredicateError::NonFiniteInput
            ))
        );
    }
}
#[test]
fn finite_f32_extremes_keep_strict_material_semantics() {
    for scale in [f32::from_bits(1), 2_f32.powi(-80), 2_f32.powi(80), f32::MAX] {
        let a = [[0., 0.], [scale, 0.], [0., scale]];
        let b = [[scale, scale], [0., scale], [scale, 0.]];
        assert_eq!(open_triangles_overlap_f32(a, a), Ok(true));
        assert_eq!(open_triangles_overlap_f32(a, b), Ok(false));
    }
}
