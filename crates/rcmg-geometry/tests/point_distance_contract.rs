//! 独立二进制有理数/3-4-5黄金关系，不拿被测区间给自己生成答案。
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{
    PointDistanceError as Error, PointDistanceRelation as Relation,
    classify_point_distance_f32 as relation,
};

fn power(exponent: i32) -> f32 {
    f32::from_bits(((exponent + 127) as u32) << 23)
}

#[test]
fn tiny_positive_residuals_are_not_swallowed_by_f32_squared_underflow() {
    assert_eq!(1e-25_f32 * 1e-25_f32, 0.0);
    assert_eq!(
        relation(XYZ::new(0.5, 0.0, 0.0), XYZ::new(0.5, 1e-25, 0.0), 1e-30),
        Ok(Relation::Outside)
    );
    assert_eq!(
        relation(XYZ::ZERO, XYZ::new(0.0, power(-110), 0.0), power(-100)),
        Ok(Relation::Within)
    );
    assert_eq!(
        relation(XYZ::ZERO, XYZ::new(0.0, -power(-90), 0.0), power(-100)),
        Ok(Relation::Outside)
    );
}

#[test]
fn exact_zero_limit_requires_identical_real_coordinates() {
    assert_eq!(
        relation(XYZ::ZERO, XYZ::new(-0.0, 0.0, -0.0), 0.0),
        Ok(Relation::Within)
    );
    assert_eq!(
        relation(XYZ::ZERO, XYZ::new(f32::from_bits(1), 0.0, 0.0), 0.0),
        Ok(Relation::Outside)
    );
    assert_eq!(
        relation(XYZ::ZERO, XYZ::ZERO, f32::from_bits(1)),
        Ok(Relation::Within)
    );
    assert_eq!(
        relation(
            XYZ::ZERO,
            XYZ::new(f32::from_bits(2), 0.0, 0.0),
            f32::from_bits(1)
        ),
        Ok(Relation::Outside)
    );
}

#[test]
fn outward_boundary_is_uncertain_while_adjacent_f32_values_are_decidable() {
    let below = f32::from_bits(1.0_f32.to_bits() - 1);
    let above = f32::from_bits(1.0_f32.to_bits() + 1);
    assert_eq!(
        relation(XYZ::ZERO, XYZ::new(below, 0.0, 0.0), 1.0),
        Ok(Relation::Within)
    );
    assert_eq!(
        relation(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0), 1.0),
        Ok(Relation::Uncertain)
    );
    assert_eq!(
        relation(XYZ::ZERO, XYZ::new(above, 0.0, 0.0), 1.0),
        Ok(Relation::Outside)
    );
}

#[test]
fn widened_before_subtraction_handles_opposite_large_finite_f32() {
    assert_eq!(
        relation(
            XYZ::new(-f32::MAX, 0.0, 0.0),
            XYZ::new(f32::MAX, 0.0, 0.0),
            f32::MAX
        ),
        Ok(Relation::Outside)
    );
}

#[test]
fn scaled_pythagorean_distance_uses_length_squared_consistently() {
    let scale = power(-100);
    let point = XYZ::new(3.0 * scale, 4.0 * scale, 0.0);
    assert_eq!(
        relation(XYZ::ZERO, point, 6.0 * scale),
        Ok(Relation::Within)
    );
    assert_eq!(
        relation(XYZ::ZERO, point, 4.0 * scale),
        Ok(Relation::Outside)
    );
    assert_eq!(
        relation(XYZ::ZERO, point, 5.0 * scale),
        Ok(Relation::Uncertain)
    );
}

#[test]
fn invalid_limit_is_checked_before_even_identical_points() {
    for limit in [-1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(
            relation(XYZ::ZERO, XYZ::ZERO, limit),
            Err(Error::InvalidLimit)
        );
    }
    assert_eq!(
        relation(XYZ::new(f32::NAN, 0.0, 0.0), XYZ::ZERO, 1.0),
        Err(Error::NonFiniteInput)
    );
}
