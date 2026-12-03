//! 手算矩形/孔和独立Fraction微三角oracle；不从旧度量函数生成期望。
use super::*;
use crate::pcurve_domain::ParameterInteriorOverlapError;
use alloc::{vec, vec::Vec};

fn rectangle(x: f32, y: f32, w: f32, h: f32) -> Vec<[f32; 2]> {
    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
}
fn domain(outer: Vec<[f32; 2]>, holes: Vec<Vec<[f32; 2]>>) -> TessellatedParameterFace {
    TessellatedParameterFace::new(outer, holes, 1.0e-5)
}

#[test]
fn certified_f32_overlap_respects_material_and_complete_holes() {
    // 手算outer面积16、孔面积4；内部孔补片严格材料交集为0，跨孔条带为1/2。
    let shell = domain(rectangle(0., 0., 4., 4.), vec![rectangle(1., 1., 2., 2.)]);
    let before = shell.clone();
    for (outer, expected) in [
        (rectangle(1., 1., 2., 2.), false),
        (rectangle(1.5, 1.5, 0.5, 0.5), false),
        (rectangle(0.5, 1.5, 1., 1.), true),
        (rectangle(4., 0., 2., 2.), false),
        (rectangle(4., 4., 2., 2.), false),
        (rectangle(-1., -1., 6., 6.), true),
        (rectangle(5., 5., 1., 1.), false),
    ] {
        let other = domain(outer, vec![]);
        assert_eq!(shell.interiors_overlap_f32_boundary(&other), Ok(expected));
        assert_eq!(other.interiors_overlap_f32_boundary(&shell), Ok(expected));
    }
    assert_eq!(shell, before);
    assert_eq!(shell.interiors_overlap_f32_boundary(&shell), Ok(true));
}

#[test]
fn positive_one_ulp_material_needs_no_representable_f32_interior_point() {
    let next = f32::from_bits(1_f32.to_bits() + 1);
    let first = domain(vec![[1., 1.], [next, 1.], [1., next]], vec![]);
    let complementary = domain(vec![[next, next], [1., next], [next, 1.]], vec![]);
    // Fraction: first面积=2^-47；四个可表示格点中没有first的严格内部点。
    assert_eq!(first.interiors_overlap_f32_boundary(&first), Ok(true));
    assert_eq!(
        first.interiors_overlap_f32_boundary(&complementary),
        Ok(false)
    );
    assert_eq!(
        first.interiors_overlap(&first),
        Err(ParameterInteriorOverlapError::Indeterminate)
    );
    for exponent in [-80, 80] {
        let scale = 2_f32.powi(exponent);
        let mirrored = domain(
            first
                .outer
                .iter()
                .map(|p| [-p[0] * scale, p[1] * scale])
                .collect(),
            vec![],
        );
        assert_eq!(mirrored.interiors_overlap_f32_boundary(&mirrored), Ok(true));
    }
}

#[test]
fn sense_and_hole_direction_do_not_rewrite_domain_material() {
    let shape = domain(rectangle(0., 0., 4., 4.), vec![rectangle(1., 1., 2., 2.)]);
    let probe = domain(rectangle(0.5, 1.5, 1., 1.), vec![]);
    let mut reversed = shape.clone();
    reversed.outer.reverse();
    reversed.holes[0].reverse();
    assert_eq!(reversed.interiors_overlap_f32_boundary(&probe), Ok(true));
    let hole = domain(rectangle(1., 1., 2., 2.), vec![]);
    assert_eq!(reversed.interiors_overlap_f32_boundary(&hole), Ok(false));
    // 原Metric公开方法和有限度量输入结果保留，不隐式升级其曲线资格。
    assert_eq!(shape.interiors_overlap(&probe), Ok(true));
    assert_eq!(shape.interiors_overlap(&hole), Ok(false));
}

#[test]
fn invalid_and_over_budget_domains_do_not_become_disjoint() {
    use ParameterF32BoundaryOverlapError as Error;
    let good = domain(rectangle(0., 0., 1., 1.), vec![]);
    let mut invalid = good.clone();
    invalid.outer[0][0] = f32::NAN;
    assert_eq!(
        good.interiors_overlap_f32_boundary(&invalid),
        Err(Error::InvalidInput)
    );
    invalid = good.clone();
    invalid.tolerance = 0.;
    assert_eq!(
        good.interiors_overlap_f32_boundary(&invalid),
        Err(Error::InvalidInput)
    );
    let zero = domain(vec![[0., 0.], [1., 0.], [2., 0.]], vec![]);
    assert_eq!(
        good.interiors_overlap_f32_boundary(&zero),
        Err(Error::Polygon(PolygonTriangulationError::DegenerateLoop))
    );
    let repeated = domain(vec![[0., 0.], [0., 0.], [1., 1.]], vec![]);
    assert_eq!(
        good.interiors_overlap_f32_boundary(&repeated),
        Err(Error::Polygon(PolygonTriangulationError::DegenerateLoop))
    );
    let over = domain(vec![[0., 0.]; 1025], vec![]);
    assert_eq!(
        over.interiors_overlap_f32_boundary(&over),
        Err(Error::ComplexityLimit)
    );
    let overflow = domain(vec![[0., 0.]; MAX_VERTICES + 1], vec![]);
    assert_eq!(
        overflow.interiors_overlap_f32_boundary(&good),
        Err(Error::ComplexityLimit)
    );
}

#[test]
fn ordered_f32_constructor_keeps_all_points_and_checks_before_indexing() {
    let ring = rectangle(0., 0., 1., 1.);
    let domain =
        TessellatedParameterFace::from_ordered_f32_boundary(ring.clone(), vec![], 1e-5).unwrap();
    assert_eq!(domain.outer_points(), ring.as_slice());
    assert_eq!(domain.interiors_overlap_f32_boundary(&domain), Ok(true));
    let mut invalid = ring;
    invalid[0][0] = f32::NAN;
    assert_eq!(
        TessellatedParameterFace::from_ordered_f32_boundary(invalid, vec![], 1e-5),
        Err(ParameterF32BoundaryOverlapError::InvalidInput)
    );
    assert_eq!(
        TessellatedParameterFace::from_ordered_f32_boundary(
            vec![[0., 0.]; MAX_VERTICES + 1],
            vec![],
            1e-5
        ),
        Err(ParameterF32BoundaryOverlapError::ComplexityLimit)
    );
}
