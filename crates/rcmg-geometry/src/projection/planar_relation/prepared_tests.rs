//! Prepared与旧公开API共用一份正文；预期来自独立Fraction literal/手算边界。
use super::*;
#[path = "prepared_tests/oracle.rs"]
mod oracle;
fn p(v: [f32; 3]) -> XYZ<f32> {
    XYZ::new(v[0], v[1], v[2])
}
fn xy() -> [XYZ<f32>; 3] {
    oracle::FRAMES[0].map(p)
}
fn q(n: i32) -> f32 {
    n as f32 / 4.
}

#[test]
fn prepared_and_legacy_entry_points_match_independent_dyadic_metric_oracle() {
    for a in oracle::POINTS {
        let frame = oracle::FRAMES[a[0] as usize].map(p);
        let uv = [q(a[1]), q(a[2])];
        let point = p([q(a[3]), q(a[4]), q(a[5])]);
        let (tol, expected) = (q(a[6]), a[7] != 0);
        let prepared = PreparedPlanarParameterRelationsF32::new(&frame, tol).unwrap();
        assert_eq!(prepared.certify_point(uv, point), Ok(expected), "{a:?}");
        assert_eq!(
            certify_planar_point_within_f32(frame, uv, point, tol),
            Ok(expected)
        );
    }
    for a in oracle::PARAMETERS {
        let frame = oracle::FRAMES[a[0] as usize].map(p);
        let first = [q(a[1]), q(a[2])];
        let second = [q(a[3]), q(a[4])];
        let (tol, expected) = (q(a[5]), a[6] != 0);
        let prepared = PreparedPlanarParameterRelationsF32::new(&frame, tol).unwrap();
        assert_eq!(
            prepared.certify_parameters(first, second),
            Ok(expected),
            "{a:?}"
        );
        assert_eq!(
            certify_planar_parameters_within_f32(frame, first, second, tol),
            Ok(expected)
        );
    }
    for a in oracle::LINES {
        let frame = oracle::FRAMES[a[0] as usize].map(p);
        let uv = [[q(a[1]), q(a[2])], [q(a[3]), q(a[4])]];
        let line = [
            p([q(a[5]), q(a[6]), q(a[7])]),
            p([q(a[8]), q(a[9]), q(a[10])]),
        ];
        let range = [a[11] as f32, a[12] as f32];
        let (tol, expected) = (q(a[13]), a[14] != 0);
        let prepared = PreparedPlanarParameterRelationsF32::new(&frame, tol).unwrap();
        assert_eq!(
            prepared.certify_line(uv, line, range),
            Ok(expected),
            "{a:?}"
        );
        assert_eq!(
            certify_planar_line_within_f32(frame, uv, line, range, tol),
            Ok(expected)
        );
    }
}

#[test]
fn wrapper_error_priority_stays_tolerance_then_frame_then_each_input() {
    let uv = [[f32::NAN, 0.], [1., 0.]];
    let line = [p([f32::INFINITY, 0., 0.]), p([1., 0., 0.])];
    for bad in [0., -1., f32::NAN, f32::INFINITY] {
        let mut frame = xy();
        frame[0].x = f32::NAN;
        assert_eq!(
            certify_planar_point_within_f32(frame, uv[0], line[0], bad),
            Err(PlanarParameterRelationError::InvalidInput)
        );
        assert_eq!(
            certify_planar_parameters_within_f32(frame, uv[0], uv[1], bad),
            Err(PlanarParameterRelationError::InvalidInput)
        );
        assert_eq!(
            certify_planar_line_within_f32(frame, uv, line, [0., 0.], bad),
            Err(PlanarParameterRelationError::InvalidInput)
        );
    }
    for (frame, expected) in [
        (
            [p([f32::NAN, 0., 0.]), xy()[1], xy()[2]],
            PlaneFrameRelationError::NonFinite,
        ),
        (
            [xy()[0], xy()[1], xy()[1]],
            PlaneFrameRelationError::Degenerate,
        ),
    ] {
        let expected = Err(PlanarParameterRelationError::Frame(expected));
        assert_eq!(
            certify_planar_point_within_f32(frame, uv[0], line[0], 1.),
            expected
        );
        assert_eq!(
            certify_planar_parameters_within_f32(frame, uv[0], uv[1], 1.),
            expected
        );
        assert_eq!(
            certify_planar_line_within_f32(frame, uv, line, [0., 0.], 1.),
            expected
        );
        assert_eq!(
            PreparedPlanarParameterRelationsF32::new(&frame, 1.).err(),
            expected.err()
        );
    }
}

#[test]
fn every_prepared_row_keeps_nonfinite_and_native_zero_domain_gates() {
    let frame = xy();
    let prepared = PreparedPlanarParameterRelationsF32::new(&frame, 1.).unwrap();
    let invalid = Err(PlanarParameterRelationError::InvalidInput);
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(prepared.certify_point([bad, 0.], p([0.; 3])), invalid);
        assert_eq!(prepared.certify_point([0.; 2], p([0., bad, 0.])), invalid);
        assert_eq!(prepared.certify_parameters([0.; 2], [0., bad]), invalid);
        assert_eq!(
            prepared.certify_line(
                [[0.; 2], [1., 0.]],
                [p([0.; 3]), p([1., 0., 0.])],
                [0., bad]
            ),
            invalid
        );
    }
    assert_eq!(
        prepared.certify_line(
            [[0.; 2], [1., 0.]],
            [p([0.; 3]), p([1., 0., 0.])],
            [-0., 0.]
        ),
        invalid
    );
    assert_eq!(
        prepared.certify_point([-0., 0.], p([-0., 0., -0.])),
        Ok(true)
    );
}

#[test]
fn represented_world_collapse_and_extreme_coefficients_keep_real_residuals() {
    let mut frame = xy();
    frame[0].x = 16_777_216.;
    assert_eq!(frame[0].x + 1., frame[0].x, "真实f32 world发生表示坍缩");
    let prepared = PreparedPlanarParameterRelationsF32::new(&frame, 0.5).unwrap();
    assert_eq!(prepared.certify_point([1., 0.], frame[0]), Ok(false));
    assert_eq!(prepared.certify_parameters([0.; 2], [1., 0.]), Ok(false));
    let inclusive = PreparedPlanarParameterRelationsF32::new(&frame, 1.).unwrap();
    assert_eq!(inclusive.certify_point([1., 0.], frame[0]), Ok(true));
    let tiny = f32::from_bits(1);
    for scale in [tiny, f32::MAX] {
        let frame = [p([0.; 3]), p([scale, 0., 0.]), p([0., scale, 0.])];
        let prepared = PreparedPlanarParameterRelationsF32::new(&frame, scale).unwrap();
        assert_eq!(prepared.certify_point([1., 0.], p([0.; 3])), Ok(true));
        assert_eq!(prepared.certify_point([2., 0.], p([0.; 3])), Ok(false));
    }
}
