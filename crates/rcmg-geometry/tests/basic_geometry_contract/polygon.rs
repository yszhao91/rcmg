//! 原审计的 2 个失败反例与 1 个正控，保留平移/尺度独立期望。
use rcmg_core::XY;
use rcmg_geometry::Polygon2;

#[test]
fn translated_unit_square_retains_unit_area() {
    let polygon = Polygon2::rectangle(XY::new(100_000.0, 100_000.0), XY::new(100_001.0, 100_001.0));
    assert_eq!(polygon.area(), 1.0);
}

#[test]
fn concavity_survives_uniform_scaling() {
    let polygon = Polygon2::new(vec![
        XY::new(0.0, 0.0),
        XY::new(2.0, 0.0),
        XY::new(1.0, 0.5),
        XY::new(2.0, 2.0),
        XY::new(0.0, 2.0),
    ]);
    assert!(!polygon.is_convex());
    assert!(!polygon.scale(1.0e-6).is_convex());
}

#[test]
fn checked_containment_preserves_translated_square_interior_and_exterior() {
    let polygon = Polygon2::rectangle(XY::new(100_000.0, 100_000.0), XY::new(100_001.0, 100_001.0));
    assert!(
        polygon
            .contains_checked(XY::new(100_000.5, 100_000.5))
            .unwrap()
    );
    assert!(
        !polygon
            .contains_checked(XY::new(100_002.0, 100_000.5))
            .unwrap()
    );
}
