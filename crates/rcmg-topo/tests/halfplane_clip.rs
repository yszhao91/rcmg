//! 独立解析面积/原始距离不等式校验凸材料裁剪与来源。
use rcmg_core::XY;
use rcmg_geometry::certified_predicates::HalfPlane2 as H;
use rcmg_topo::polygon::{
    ClipConstraint, HalfPlaneClipError as E, HalfPlaneClipOptions as O,
    clip_halfplanes_to_box as clip,
};
fn p(x: f64, y: f64) -> XY<f64> {
    XY::new(x, y)
}
fn box_() -> [XY<f64>; 2] {
    [p(-2., -2.), p(2., 2.)]
}
fn area(v: &[XY<f64>]) -> f64 {
    if v.len() < 3 {
        return 0.;
    }
    let o = v[0];
    (1..v.len() - 1)
        .map(|i| {
            let a = v[i] - o;
            let b = v[i + 1] - o;
            (a.x * b.y - a.y * b.x) * 0.5
        })
        .sum()
}
#[test]
fn rectangle_triangle_and_coincident_cut_have_expected_area_and_sources() {
    let original = clip(box_(), &[], O::default(), |_| true).unwrap();
    assert_eq!(area(&original.polygon.vertices), 16.);
    assert_eq!(original.incoming_constraints.len(), 4);
    let lower_left = H::left_of_line(p(2., -2.), p(-2., 2.)).unwrap();
    let coincident = H::left_of_line(p(-2., -2.), p(2., -2.)).unwrap();
    let result = clip(box_(), &[lower_left, coincident], O::default(), |_| true).unwrap();
    assert!((area(&result.polygon.vertices) - 8.).abs() < 1e-12);
    assert_eq!(result.polygon.vertices.len(), 3);
    assert!(
        result
            .incoming_constraints
            .contains(&ClipConstraint::HalfPlane(0))
    );
    assert!(
        !result
            .incoming_constraints
            .contains(&ClipConstraint::HalfPlane(1))
    );
    for c in &result.vertex_bounds_m {
        assert!(
            c.iter()
                .all(|b| b.lower().is_finite() && b.upper().is_finite())
        )
    }
}
#[test]
fn outside_line_point_and_zero_box_are_valid_empty_material() {
    for line in [
        H::left_of_line(p(3., 2.), p(3., -2.)).unwrap(),
        H::left_of_line(p(2., 2.), p(2., -2.)).unwrap(),
        H::left_of_line(p(1., 3.), p(3., 1.)).unwrap(),
    ] {
        let result = clip(box_(), &[line], O::default(), |_| true).unwrap();
        assert!(result.polygon.vertices.is_empty(), "{:?}", result.polygon);
    }
    assert!(
        clip([p(1., 0.), p(1., 2.)], &[], O::default(), |_| true)
            .unwrap()
            .polygon
            .vertices
            .is_empty()
    );
}
#[test]
fn bisector_cell_matches_distance_inequalities_and_permutation() {
    let site = p(0., 0.);
    let others = [p(-2., 0.), p(2., 0.), p(0., -2.), p(0., 2.), p(2., 2.)];
    let mut planes: Vec<_> = others
        .iter()
        .map(|&q| H::nearer_point(site, q).unwrap())
        .collect();
    for _ in 0..planes.len() {
        let result = clip(box_(), &planes, O::default(), |_| true).unwrap();
        assert!((area(&result.polygon.vertices) - 4.).abs() < 1e-12);
        for q in &result.polygon.vertices {
            assert!(others.iter().all(
                |b| q.x * q.x + q.y * q.y <= (q.x - b.x).powi(2) + (q.y - b.y).powi(2) + 1e-12
            ));
        }
        planes.rotate_left(1);
    }
}
#[test]
fn translation_and_scale_are_not_lost_in_plane_coefficients() {
    for (o, s) in [(0., 1e-30), (0., 1e30), (1e12, 1.)] {
        let bounds = [p(o - 2. * s, o - 2. * s), p(o + 2. * s, o + 2. * s)];
        let cut = H::nearer_point(p(o - s, o), p(o + s, o)).unwrap();
        let result = clip(bounds, &[cut], O::default(), |_| true).unwrap();
        assert!((area(&result.polygon.vertices) / (s * s) - 8.).abs() < 1e-10);
    }
}
#[test]
fn budgets_cancellation_and_invalid_input_never_return_partial_material() {
    assert_eq!(
        clip(
            box_(),
            &[],
            O {
                max_vertices: 3,
                ..O::default()
            },
            |_| true
        )
        .unwrap_err(),
        E::BudgetExceeded
    );
    assert_eq!(
        clip(
            box_(),
            &[],
            O {
                max_work: 0,
                ..O::default()
            },
            |_| true
        )
        .unwrap_err(),
        E::BudgetExceeded
    );
    assert_eq!(
        clip(box_(), &[], O::default(), |_| false).unwrap_err(),
        E::Cancelled
    );
    assert_eq!(
        clip([p(2., 1.), p(1., 2.)], &[], O::default(), |_| true).unwrap_err(),
        E::InvalidBounds
    );
    assert_eq!(
        clip([p(0., 0.), p(f64::NAN, 1.)], &[], O::default(), |_| true).unwrap_err(),
        E::InvalidBounds
    );
    let mut previous = 0;
    clip(box_(), &[], O::default(), |n| {
        assert!(n >= previous);
        previous = n;
        true
    })
    .unwrap();
}
