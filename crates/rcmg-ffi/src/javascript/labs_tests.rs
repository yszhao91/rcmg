//! 独立解析预期只验证数组边界与原算法结果，不在产品绑定中重写算法。
use super::{curves, matrix, polynomial, spatial};

const MATRIX: [f64; 16] = [
    2., 0., 0., 0., 0., 3., 0., 0., 0., 0., 4., 0., 5., -7., 11., 1.,
];
const CONTROLS: [f64; 12] = [0., 0., 0., 0., 4., 2., 4., 4., 2., 4., 0., 0.];
const BOXES: [f64; 18] = [
    -3., 0., 0., -1., 1., 1., 0., 0., 0., 1., 1., 1., 4., 0., 0., 5., 1., 1.,
];
const QUERY: [f64; 6] = [1., 0., 0., 4., 1., 1.];
const ROOT_TOL: [f64; 3] = [1e-10, 1e-12, 0.];

#[test]
fn matrix_column_layout_translation_and_direction_have_independent_values() {
    let points = [1., 2., 3., 1., 1., 2., 3., 0.];
    assert_eq!(
        matrix::transform_points4(&MATRIX, &points, 34).unwrap(),
        [7., -1., 23., 1., 2., 6., 12., 0.]
    );
    assert_eq!(
        matrix::transform_points4(&MATRIX, &points, 33).unwrap_err(),
        "WorkBudgetExceeded"
    );
    assert!(matrix::transform_points4(&MATRIX, &points[..7], 100).is_err());
    let mut overflow = MATRIX;
    overflow[0] = f64::MAX;
    assert_eq!(
        matrix::transform_points4(&overflow, &[2., 0., 0., 1.], 100).unwrap_err(),
        "NonFiniteData"
    );
}

#[test]
fn bezier_sampling_preserves_endpoints_shape_and_f64_precision() {
    // 解析形状 x=12t²-8t³，y=12t(1-t)，z=y/2。
    let output = curves::sample_bezier3(&CONTROLS, &[0., 0.25, 0.5, 1.], 100).unwrap();
    assert_eq!(
        output,
        [0., 0., 0., 0.625, 2.25, 1.125, 2., 3., 1.5, 4., 0., 0.]
    );
    let mut translated = CONTROLS;
    for point in translated.as_chunks_mut::<3>().0 {
        point[0] += 33_554_433.0;
    }
    let output = curves::sample_bezier3(&translated, &[0.5], 100).unwrap();
    assert_eq!(output, [33_554_435.0, 3.0, 1.5]);
    assert!(curves::sample_bezier3(&CONTROLS, &[-0.1], 100).is_err());
    assert!(curves::sample_bezier3(&CONTROLS, &[f64::NAN], 100).is_err());
    assert_eq!(
        curves::sample_bezier3(&CONTROLS, &[0.5], 0).unwrap_err(),
        "WorkBudgetExceeded"
    );
}

#[test]
fn bvh_exports_original_bounds_ids_and_inclusive_touch_queries() {
    let output = spatial::query_bvh(&BOXES, &QUERY, 100, 100).unwrap();
    assert_eq!(&output[..2], &[5., 2.]);
    assert!(output[2] >= 3. && output[2] <= 5.);
    assert_eq!(output[3], 2.);
    assert_eq!(&output[4..10], &[-3., 0., 0., 5., 1., 1.]);
    assert_eq!(&output[49..], &[1., 2.]);
    let mut seen = [false; 3];
    for node in output[4..49].as_chunks::<9>().0 {
        if node[8] >= 0. {
            let id = node[8] as usize;
            assert!(!seen[id]);
            seen[id] = true;
            assert_eq!(&node[..6], &BOXES[6 * id..6 * id + 6]);
            assert_eq!(&node[6..8], &[-1., -1.]);
        } else {
            for child in &node[6..8] {
                assert!((0.0..5.0).contains(child));
                let child = &output[4 + 9 * (*child as usize)..];
                for axis in 0..3 {
                    assert!(node[axis] <= child[axis]);
                    assert!(node[axis + 3] >= child[axis + 3]);
                }
            }
        }
    }
    assert!(seen.into_iter().all(|value| value));
}

#[test]
fn bvh_rejects_narrowing_invalid_bounds_and_exhausted_query_budgets() {
    let mut invalid = BOXES;
    invalid[0] = 0.1; // f64有效，但不能伪装成原f32索引的同一点。
    assert_eq!(
        spatial::query_bvh(&invalid, &QUERY, 100, 100).unwrap_err(),
        "BvhCoordinateRequiresExactBoundedF32"
    );
    invalid = BOXES;
    invalid[0] = 2.;
    assert!(
        spatial::query_bvh(&invalid, &QUERY, 100, 100)
            .unwrap_err()
            .contains("InvalidBounds")
    );
    assert!(
        spatial::query_bvh(&BOXES, &QUERY, 0, 100)
            .unwrap_err()
            .contains("Nodes")
    );
    assert!(
        spatial::query_bvh(&BOXES, &QUERY, 100, 1)
            .unwrap_err()
            .contains("Candidates")
    );
    assert_eq!(
        spatial::query_bvh(&[], &QUERY, 0, 0).unwrap(),
        [0., 0., 0., 0.]
    );
    let mut invalid_query = QUERY;
    invalid_query[0] = f64::NAN;
    assert!(spatial::query_bvh(&[], &invalid_query, 0, 0).is_err());
}

#[test]
fn polynomial_plot_and_root_intervals_match_three_known_roots() {
    // (x-1)(x-2)(x-3)，不以另一次调用求根核作为预期。
    let coefficients = [-6., 11., -6., 1.];
    assert_eq!(
        polynomial::sample(&coefficients, &[0., 1., 1.5, 2., 3., 4.], 100).unwrap(),
        [-6., 0., 0.375, 0., 0., 6.]
    );
    let roots = polynomial::isolate_roots(&coefficients, &[0., 4.], &ROOT_TOL, 128).unwrap();
    assert_eq!(roots[0], 0.);
    assert_eq!(roots[1], 3.);
    assert_eq!(roots[3], 3.);
    for (root, expected) in roots[4..].as_chunks::<5>().0.iter().zip([1., 2., 3.]) {
        assert!(root[0] <= expected && root[1] >= expected);
        assert!((root[2] - expected).abs() <= 1e-10);
        assert!(root[3] <= 1e-9);
        assert_eq!(root[4], 1.);
    }
}

#[test]
fn polynomial_limit_zero_polynomial_and_range_errors_are_not_success() {
    let report = polynomial::isolate_roots(&[-2., 0., 1.], &[0., 2.], &ROOT_TOL, 1).unwrap();
    assert_eq!(report[0], 1.);
    assert_eq!(report[1], 1.);
    assert!(report[5] - report[4] > ROOT_TOL[0]);
    assert!(
        polynomial::isolate_roots(&[0.], &[0., 2.], &ROOT_TOL, 128)
            .unwrap_err()
            .contains("ZeroPolynomial")
    );
    assert!(polynomial::isolate_roots(&[1., 1.], &[2., 0.], &ROOT_TOL, 128).is_err());
    assert!(
        polynomial::sample(&[f64::MAX, f64::MAX], &[2.], 100)
            .unwrap_err()
            .contains("NonFiniteData")
    );
    assert_eq!(
        polynomial::sample(&[1.], &[1.], 0).unwrap_err(),
        "WorkBudgetExceeded"
    );
    assert!(polynomial::isolate_roots(&[1.; 10], &[0., 2.], &ROOT_TOL, 128).is_err());
}
