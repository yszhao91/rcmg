use super::*;
use core::cmp::Ordering;

#[test]
fn reusable_evidence_binds_exact_two_thirds_to_point_and_both_native_rounds() {
    let a = [[-1., -2.], [1., -1.]];
    let b = [[-1., 0.], [1., -2.]];
    let LineIncidenceExact::Point(evidence) = certify_line_incidence_exact_f32(a, b).unwrap()
    else {
        panic!()
    };
    // 独立有理值：t=u=2/3，point=(1/3,-4/3)；各自point(RN(t))不是共同点证书。
    assert_eq!(
        evidence.round_point().unwrap().map(f32::to_bits),
        [1051372203, 3215633067]
    );
    for side in 0..2 {
        assert_eq!(
            evidence.round_parameter(side, [0., 1.]).unwrap().to_bits(),
            (2_f32 / 3.).to_bits()
        );
        assert_eq!(
            evidence.round_parameter(side, [-2., 1.]).unwrap().to_bits(),
            0
        );
        assert_eq!(
            evidence
                .round_parameter(side, [-0., -0.])
                .unwrap()
                .to_bits(),
            (-0_f32).to_bits()
        );
    }
    assert_eq!(evidence.round_parameter(1, [7., 4.]).unwrap(), 5.);
    assert_eq!(
        evidence.round_parameter(2, [0., 1.]),
        Err(LineIncidenceError::InvalidInput)
    );
    assert_eq!(
        evidence.round_parameter(0, [f32::NAN, 1.]),
        Err(LineIncidenceError::InvalidInput)
    );
    let parameters = evidence.into_parameters();
    assert_eq!(parameters[0].compare(&parameters[1]), Ordering::Equal);
}
