//! 公开原两点参数域与连续交集合同；不以epsilon改变作者集合。
use rcmg_geometry::line_incidence::{
    LineIncidenceError, LineIncidenceExact as Hit, LineParameterDomain as Domain,
    certify_line_incidence_domains_f32 as query,
};

#[test]
fn nine_domains_share_original_point_and_parameters_at_all_scales() {
    for scale in [1e-12_f32, 1., 1e12] {
        for a in [Domain::Segment, Domain::Ray, Domain::Infinite] {
            for b in [Domain::Segment, Domain::Ray, Domain::Infinite] {
                let Hit::Point(hit) = query(
                    [[-scale, 0.], [scale, 0.]],
                    a,
                    [[0., -scale], [0., scale]],
                    b,
                )
                .unwrap() else {
                    panic!("unique crossing")
                };
                let storage = hit.round_within(scale * 1e-5).unwrap().unwrap();
                assert_eq!(storage.point, [0., 0.]);
                assert_eq!(storage.parameters, [0.5, 0.5]);
            }
        }
    }
}
#[test]
fn exact_domain_rejection_does_not_use_world_tolerance() {
    let a = [[0., 0.], [1., 0.]];
    let b = [[-1e-6, -1.], [-1e-6, 1.]];
    assert!(matches!(
        query(a, Domain::Ray, b, Domain::Infinite).unwrap(),
        Hit::Disjoint
    ));
    let Hit::Point(p) = query(a, Domain::Infinite, b, Domain::Infinite).unwrap() else {
        panic!()
    };
    assert_eq!(p.round_parameter(0, [0., 1.]).unwrap(), -1e-6);
}
#[test]
fn collinear_intersections_preserve_half_and_whole_unbounded_sets() {
    let a = [[0., 0.], [1., 0.]];
    let Hit::Overlap(whole) =
        query(a, Domain::Infinite, [[3., 0.], [2., 0.]], Domain::Infinite).unwrap()
    else {
        panic!()
    };
    assert!(whole.boundaries().iter().all(Option::is_none));
    assert!(whole.into_ends().is_err());
    let Hit::Overlap(half) = query(a, Domain::Ray, [[3., 0.], [4., 0.]], Domain::Ray).unwrap()
    else {
        panic!()
    };
    assert_eq!(
        half.boundaries()[0]
            .as_ref()
            .unwrap()
            .round_point()
            .unwrap(),
        [3., 0.]
    );
    assert!(half.boundaries()[1].is_none());
    let Hit::Overlap(bounded) = query(a, Domain::Ray, [[3., 0.], [2., 0.]], Domain::Ray).unwrap()
    else {
        panic!()
    };
    assert_eq!(
        bounded.ends().unwrap().map(|p| p.round_point().unwrap()),
        [[0., 0.], [3., 0.]]
    );
    assert!(matches!(
        query(a, Domain::Ray, [[0., 0.], [-1., 0.]], Domain::Ray).unwrap(),
        Hit::Point(_)
    ));
    assert!(matches!(
        query(a, Domain::Ray, [[-1., 0.], [-2., 0.]], Domain::Ray).unwrap(),
        Hit::Disjoint
    ));
}
#[test]
fn reversing_first_source_reverses_boundary_order_and_preserves_parameters() {
    let Hit::Overlap(p) = query(
        [[3., 0.], [2., 0.]],
        Domain::Ray,
        [[0., 0.], [1., 0.]],
        Domain::Ray,
    )
    .unwrap() else {
        panic!()
    };
    let ends = p.ends().unwrap();
    assert_eq!(ends.map(|p| p.round_point().unwrap()), [[3., 0.], [0., 0.]]);
    assert_eq!(
        ends.map(|p| p.round_parameter(0, [0., 1.]).unwrap()),
        [0., 3.]
    );
}
#[test]
fn invalid_inputs_are_errors_not_disjoint_and_rounding_has_own_budget() {
    for bad in [
        [[0., 0.], [0., 0.]],
        [[f32::NAN, 0.], [1., 0.]],
        [[0., 0.], [f32::INFINITY, 0.]],
    ] {
        assert!(matches!(
            query(bad, Domain::Infinite, [[0., 0.], [1., 1.]], Domain::Ray),
            Err(LineIncidenceError::InvalidInput)
        ));
    }
    let Hit::Point(p) = query(
        [[0., 0.], [3., 1.]],
        Domain::Infinite,
        [[1., 0.], [1., 1.]],
        Domain::Infinite,
    )
    .unwrap() else {
        panic!()
    };
    assert!(p.round_within(1e-12).unwrap().is_none());
    assert!(p.round_within(1e-5).unwrap().is_some());
    assert_eq!(p.round_within(0.), Err(LineIncidenceError::InvalidInput));
}
