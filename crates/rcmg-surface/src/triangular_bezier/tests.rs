use super::*;

#[test]
fn affine_triangle_has_exact_jet() {
    let surface = RationalTriangularBezierSurface::polynomial(
        1,
        alloc::vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
        ],
    )
    .expect("一次三角曲面应有效");
    let jet = surface.evaluate_jet(0.2, 0.3).expect("三角域内部应可求值");
    assert!((jet.point - XYZ::new(0.2, 0.3, 0.0)).length() < 1.0e-6);
    assert!((surface.derivative_u(0.2, 0.3).unwrap() - XYZ::new(1.0, 0.0, 0.0)).length() < 1.0e-6);
    assert!((surface.derivative_v(0.2, 0.3).unwrap() - XYZ::new(0.0, 1.0, 0.0)).length() < 1.0e-6);
    assert!((surface.normal(0.2, 0.3).unwrap() - XYZ::new(0.0, 0.0, 1.0)).length() < 1.0e-6);
}

#[test]
fn quadratic_derivatives_match_centered_difference() {
    let surface = RationalTriangularBezierSurface::new(
        2,
        alloc::vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.5, 0.2),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.5, 0.0, -0.1),
            XYZ::new(0.5, 0.5, 0.4),
            XYZ::new(1.0, 0.0, 0.0),
        ],
        alloc::vec![1.0, 0.8, 1.0, 1.2, 0.9, 1.0],
    )
    .expect("有理二次三角曲面应有效");
    let (u, v, step) = (0.31, 0.27, 1.0e-3);
    let jet = surface.evaluate_jet(u, v).expect("内部射流应有效");
    let numeric_u = (surface.evaluate(u + step, v).unwrap()
        - surface.evaluate(u - step, v).unwrap())
        / (2.0 * step);
    let numeric_v = (surface.evaluate(u, v + step).unwrap()
        - surface.evaluate(u, v - step).unwrap())
        / (2.0 * step);
    assert!((jet.derivative_u - numeric_u).length() < 2.0e-4);
    assert!((jet.derivative_v - numeric_v).length() < 2.0e-4);
}

#[test]
fn position_evaluation_is_independent_from_singular_normal() {
    let surface = RationalTriangularBezierSurface::polynomial(
        1,
        alloc::vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
    )
    .expect("退化参数三角仍具有有限位置映射");

    assert!(surface.evaluate(0.2, 0.3).is_ok());
    assert_eq!(
        surface.normal(0.2, 0.3),
        Err(TriangularBezierError::SingularNormal)
    );
}
