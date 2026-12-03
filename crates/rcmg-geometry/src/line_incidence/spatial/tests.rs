use super::*;

#[test]
fn coplanar_spatial_cross_reuses_exact_parameters_and_third_coordinate() {
    let first = [[0., 0., 0.], [3., 3., 6.]];
    let second = [[0., 2., 2.], [2., 0., 2.]];
    let LineIncidence3DExact::Point(point) =
        certify_line_incidence_3d_exact_f32(first, second).unwrap()
    else {
        panic!("真正三维交点");
    };
    assert_eq!(point.round_point().unwrap(), [1., 1., 2.]);
    assert_eq!(
        point.round_parameter(0, [2., 4.]).unwrap().to_bits(),
        (8. / 3.0f32).to_bits()
    );
    assert_eq!(point.round_parameter(1, [4., 2.]).unwrap(), 3.);
    for (bound, exact) in point.point_bounds().unwrap().into_iter().zip([1., 1., 2.]) {
        assert!(bound.lower() <= exact && bound.upper() >= exact);
    }
    let parameters = point.into_parameters();
    assert_eq!(
        parameters[0].compare_endpoint(false),
        core::cmp::Ordering::Greater
    );
    assert_eq!(
        parameters[0].compare_endpoint(true),
        core::cmp::Ordering::Less
    );
}
#[test]
fn same_projection_skew_and_parallel_near_lines_are_disjoint_without_welding() {
    let first = [[0., 0., 0.], [1., 1., 0.]];
    for second in [
        [[0., 1., 1.], [1., 0., 1.]],
        [[0., 0., f32::from_bits(1)], [1., 1., f32::from_bits(1)]],
    ] {
        assert!(matches!(
            certify_line_incidence_3d_exact_f32(first, second).unwrap(),
            LineIncidence3DExact::Disjoint
        ));
    }
}
#[test]
fn vertical_overlap_reversed_direction_preserves_both_native_ends() {
    let LineIncidence3DExact::Overlap(overlap) = certify_line_incidence_3d_exact_f32(
        [[1., 2., 0.], [1., 2., 3.]],
        [[1., 2., 2.], [1., 2., 1.]],
    )
    .unwrap() else {
        panic!("三维正长重合");
    };
    let [first, last] = overlap.into_ends();
    assert_eq!(first.round_point().unwrap(), [1., 2., 1.]);
    assert_eq!(last.round_point().unwrap(), [1., 2., 2.]);
    assert_eq!(first.round_parameter(1, [7., 9.]).unwrap(), 9.);
    assert_eq!(last.round_parameter(1, [7., 9.]).unwrap(), 7.);
    assert_eq!(
        first.round_parameter(0, [2., 4.]).unwrap().to_bits(),
        (8. / 3.0f32).to_bits()
    );
    assert_eq!(
        last.round_parameter(0, [2., 4.]).unwrap().to_bits(),
        (10. / 3.0f32).to_bits()
    );
}
#[test]
fn endpoint_and_projection_collapse_do_not_lose_z_or_accept_bad_inputs() {
    let LineIncidence3DExact::Point(point) = certify_line_incidence_3d_exact_f32(
        [[0., 0., 0.], [0., 0., 1.]],
        [[0., 0., 1.], [1., 0., 1.]],
    )
    .unwrap() else {
        panic!("共享原端点");
    };
    assert_eq!(point.round_point().unwrap(), [0., 0., 1.]);
    assert_eq!(point.round_parameter(0, [-0., 5.]).unwrap(), 5.);
    assert_eq!(
        point.round_parameter(1, [-0., 5.]).unwrap().to_bits(),
        (-0.0f32).to_bits()
    );
    assert!(matches!(
        certify_line_incidence_3d_exact_f32([[0.; 3]; 2], [[0.; 3], [1.; 3]]),
        Err(Error::InvalidInput)
    ));
    assert!(matches!(
        certify_line_incidence_3d_exact_f32([[0.; 3], [f32::NAN, 0., 0.]], [[0.; 3], [1.; 3]]),
        Err(Error::InvalidInput)
    ));
}
