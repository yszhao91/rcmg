//! 解析几何预期与旧扫描差分并用；不以两条生产路径相等代替独立oracle。
use rcmg_topo::{
    ParameterFaceLocation as Location, PreparedParameterLoop, classify_parameter_loop,
};

fn subdivide(corners: &[[f32; 2]], count: usize) -> Vec<[f32; 2]> {
    assert!(count >= corners.len());
    let mut result = Vec::new();
    for (edge, &a) in corners.iter().enumerate() {
        let b = corners[(edge + 1) % corners.len()];
        let segments = count / corners.len() + usize::from(edge < count % corners.len());
        for i in 0..segments {
            let t = i as f32 / segments as f32;
            result.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    assert_eq!(result.len(), count);
    result
}

fn square(count: usize) -> Vec<[f32; 2]> {
    subdivide(&[[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]], count)
}

#[test]
fn analytic_shapes_match_across_index_threshold_winding_translation_and_scale() {
    use Location::{Boundary, Inside, Outside};
    let cases = [
        (
            vec![[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]],
            vec![
                ([0.0, 0.0], Inside),
                ([3.0, 0.0], Outside),
                ([2.0, 0.0], Boundary),
            ],
        ),
        (
            vec![
                [0.0, 0.0],
                [4.0, 0.0],
                [4.0, 1.0],
                [1.0, 1.0],
                [1.0, 4.0],
                [0.0, 4.0],
            ],
            vec![
                ([0.5, 3.0], Inside),
                ([3.0, 0.5], Inside),
                ([2.0, 2.0], Outside),
                ([1.0, 2.0], Boundary),
            ],
        ),
        // 蝴蝶结采用奇偶填充：上下叶有材料，两侧为空，交叉点为边界。
        (
            vec![[-2.0, -2.0], [2.0, 2.0], [-2.0, 2.0], [2.0, -2.0]],
            vec![
                ([0.0, 1.5], Inside),
                ([0.0, -1.5], Inside),
                ([1.5, 0.0], Outside),
                ([0.0, 0.0], Boundary),
            ],
        ),
    ];
    for (corners, queries) in cases {
        for count in [31, 32, 33] {
            for (scale, offset) in [
                (0.25, [0.0, 0.0]),
                (1.0, [128.0, -64.0]),
                (32.0, [-128.0, 64.0]),
            ] {
                let transform = |p: [f32; 2]| [p[0] * scale + offset[0], p[1] * scale + offset[1]];
                let boundary = subdivide(&corners, count)
                    .into_iter()
                    .map(transform)
                    .collect::<Vec<_>>();
                for reversed in [false, true] {
                    let mut oriented = boundary.clone();
                    if reversed {
                        oriented.reverse();
                    }
                    let tolerance = scale / 64.0;
                    let prepared = PreparedParameterLoop::new(&oriented, 0.0, tolerance);
                    for &(point, expected) in &queries {
                        let point = transform(point);
                        assert_eq!(
                            prepared.classify(point),
                            expected,
                            "count={count} reverse={reversed} scale={scale} point={point:?}"
                        );
                        assert_eq!(
                            classify_parameter_loop(point, &oriented, 0.0, tolerance),
                            expected
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn tolerance_boundary_is_inclusive_without_widening_indexed_results() {
    use Location::{Boundary, Inside, Outside};
    let queries = [
        ([2.125, 0.0], Boundary),
        ([2.125_f32.next_up(), 0.0], Outside),
        ([1.875, 0.0], Boundary),
        ([1.875_f32.next_down(), 0.0], Inside),
        ([2.0625, 2.0625], Boundary),
        ([2.125, 2.125], Outside),
    ];
    for count in [31, 32, 33] {
        let boundary = square(count);
        let prepared = PreparedParameterLoop::new(&boundary, 0.0, 0.125);
        for (point, expected) in queries {
            assert_eq!(
                prepared.classify(point),
                expected,
                "count={count} point={point:?}"
            );
            assert_eq!(
                classify_parameter_loop(point, &boundary, 0.0, 0.125),
                expected
            );
        }
    }
}

#[test]
fn periodic_seam_reuses_one_boundary_and_invalid_period_keeps_nonperiodic_semantics() {
    use Location::{Boundary, Inside, Outside};
    for count in [31, 32, 33] {
        let boundary = subdivide(&[[6.0, -1.0], [7.0, -1.0], [7.0, 1.0], [6.0, 1.0]], count);
        let prepared = PreparedParameterLoop::new(&boundary, 8.0, 0.01);
        for (point, expected) in [
            ([-1.5, 0.0], Inside),
            ([-1.0, 0.0], Boundary),
            ([-3.0, 0.0], Outside),
            ([14.5, 0.0], Inside),
        ] {
            assert_eq!(prepared.classify(point), expected);
            assert_eq!(
                classify_parameter_loop(point, &boundary, 8.0, 0.01),
                expected
            );
        }
        for period in [0.0, -8.0, f32::INFINITY, f32::NAN] {
            let prepared = PreparedParameterLoop::new(&boundary, period, 0.01);
            assert_eq!(prepared.classify([-1.5, 0.0]), Outside);
            assert_eq!(prepared.classify([6.5, 0.0]), Inside);
        }
    }
}

#[test]
fn periodic_center_preserves_original_f32_accumulation_and_half_rounding() {
    let base = 4_194_304.0_f32;
    let boundary = subdivide(
        &[
            [base, 0.0],
            [base + 3.0, 0.0],
            [base + 3.0, 2.0],
            [base, 2.0],
        ],
        32,
    );
    let original_center = boundary.iter().map(|p| p[0]).sum::<f32>() / 32.0;
    let widened_center = boundary.iter().map(|p| f64::from(p[0])).sum::<f64>() / 32.0;
    assert_eq!(original_center, base + 1.0);
    assert_eq!(widened_center, f64::from(base) + 1.5);
    let point = [base + 3.0, 1.0];
    // 原f32中心下(-2/4).round()=-1，归约到base-1在环外；若偷偷改f64中心则落原右边界。
    assert_eq!(
        classify_parameter_loop(point, &boundary, 4.0, 0.125),
        Location::Outside
    );
    assert_eq!(
        PreparedParameterLoop::new(&boundary, 4.0, 0.125).classify(point),
        Location::Outside
    );
    assert_eq!(
        PreparedParameterLoop::new(&boundary, 0.0, 0.125).classify(point),
        Location::Boundary
    );
}

#[test]
fn invalid_options_short_rings_and_nonfinite_inputs_keep_scalar_contract() {
    let boundary = square(32);
    for tolerance in [0.0, -0.01, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            PreparedParameterLoop::new(&boundary, 0.0, tolerance).classify([0.0, 0.0]),
            Location::Outside
        );
    }
    for count in 0..3 {
        assert_eq!(
            PreparedParameterLoop::new(&boundary[..count], 8.0, 0.01).classify([0.0, 0.0]),
            Location::Outside
        );
    }
    for point in [
        [f32::NAN, 0.0],
        [0.0, f32::NAN],
        [f32::INFINITY, 0.0],
        [f32::NEG_INFINITY, 0.0],
        [0.0, f32::INFINITY],
    ] {
        assert_eq!(
            PreparedParameterLoop::new(&boundary, 0.0, 0.01).classify(point),
            Location::Outside
        );
    }
    for count in [31, 32, 33] {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut invalid = square(count);
            for point in &mut invalid {
                if point[0] == 2.0 {
                    point[0] = value;
                }
            }
            let prepared = PreparedParameterLoop::new(&invalid, 0.0, 0.01);
            for point in [[-3.0, 0.0], [0.0, 0.0], [3.0, 0.0]] {
                assert_eq!(
                    prepared.classify(point),
                    classify_parameter_loop(point, &invalid, 0.0, 0.01)
                );
            }
            if value.is_nan() {
                // 原扫描会忽略含NaN的右侧交点，只计左侧：不能将所有非法boundary一律改为Outside。
                assert_eq!(prepared.classify([-3.0, 0.0]), Location::Inside);
            }
        }
    }
}

#[test]
fn finite_extremes_preserve_original_scan_when_index_arithmetic_is_not_qualified() {
    for scale in [f32::MIN_POSITIVE / 16.0, 1.0e-20, 1.0e20, 1.0e37] {
        let boundary = square(32)
            .into_iter()
            .map(|p| [p[0] * scale, p[1] * scale])
            .collect::<Vec<_>>();
        let tolerance = scale / 64.0;
        for period in [0.0, 8.0 * scale] {
            let prepared = PreparedParameterLoop::new(&boundary, period, tolerance);
            for p in [[0.0, 0.0], [3.0, 0.0], [2.0, 0.0], [-1.0, 1.0]] {
                let point = [p[0] * scale, p[1] * scale];
                assert_eq!(
                    prepared.classify(point),
                    classify_parameter_loop(point, &boundary, period, tolerance),
                    "scale={scale} period={period} point={point:?}"
                );
            }
        }
    }
}
