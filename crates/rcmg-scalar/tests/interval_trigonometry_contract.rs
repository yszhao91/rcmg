//! 不使用libm作为唯一oracle：解析极值/奇偶性与独立有理高精度参考共同核验。
use rcmg_scalar::Interval64 as I;

fn valid(value: I) {
    assert!(value.lower().is_finite() && value.upper().is_finite());
    assert!(-1. <= value.lower() && value.lower() <= value.upper() && value.upper() <= 1.);
}

#[test]
fn zero_is_exact_and_narrow_point_bounds_contain_independent_references() {
    assert_eq!(
        I::point(0.).unwrap().sin_cos_outward(),
        Some((I::point(0.).unwrap(), I::point(1.).unwrap()))
    );
    // 参考由BigInt有理数直接展开到200/201次，尾项绝对值<1e-130。
    // 不复用生产半角、区间算术、倍角或系统sin/cos；以下f64参考两侧各扩一格。
    let reference = [
        (0.125, 0.12467473338522769, 0.992197667229329),
        (1., 0.8414709848078965, 0.5403023058681398),
        (4., -0.7568024953079282, -0.6536436208636119),
        (16., -0.2879033166650653, -0.9576594803233847),
    ];
    for (x, s, c) in reference {
        for sign in [-1., 1.] {
            let (sin, cos) = I::point(sign * x).unwrap().sin_cos_outward().unwrap();
            for (interval, expected) in [(sin, sign * s), (cos, c)] {
                valid(interval);
                assert!(
                    interval.contains(f64::next_down(expected)),
                    "{x}: {interval:?}"
                );
                assert!(
                    interval.contains(f64::next_up(expected)),
                    "{x}: {interval:?}"
                );
                assert!(
                    interval.width() < 1e-10,
                    "常用角域点界不应退化为整圆：{interval:?}"
                );
            }
        }
    }
}

#[test]
fn intervals_crossing_positive_and_negative_extrema_keep_the_exact_extremum() {
    // π/2严格位于这对相邻机器数之间；正负极值及零点均由解析恒等式给出。
    let h = core::f64::consts::FRAC_PI_2;
    for sign in [-1., 1.] {
        let midpoint = sign * h;
        let input = I::new(midpoint.next_down(), midpoint.next_up()).unwrap();
        let (sin, cos) = input.sin_cos_outward().unwrap();
        assert!(sin.contains(sign));
        assert!(cos.contains(0.));
        for value in [sin, cos] {
            valid(value);
            assert!(value.width() < 1e-10);
        }
    }
}

#[test]
fn very_narrow_and_subnormal_intervals_do_not_lose_containment() {
    let input = I::new(1., 1_f64.next_up()).unwrap();
    let (sin, cos) = input.sin_cos_outward().unwrap();
    assert!(sin.contains(0.8414709848078965));
    assert!(cos.contains(0.5403023058681398));
    assert!(sin.width() < 1e-10 && cos.width() < 1e-10);
    // 0<sin(minsub)<minsub、cos(minsub)<1，差值小于任何f64步长。
    let tiny = f64::from_bits(1);
    let (sin, cos) = I::new(-tiny, tiny).unwrap().sin_cos_outward().unwrap();
    assert!(sin.contains(-tiny) && sin.contains(tiny));
    assert!(cos.contains(1.));
    assert!(sin.width() < 1e-300 && cos.width() < 1e-12);
}

#[test]
fn full_ranges_keep_extrema_and_subdivision_shrinks_the_enclosure() {
    let unit = I::new(-1., 1.).unwrap();
    assert_eq!(
        I::new(-4., 4.).unwrap().sin_cos_outward(),
        Some((unit, unit))
    );
    let (sin, cos) = I::new(-0.25, 0.25).unwrap().sin_cos_outward().unwrap();
    valid(sin);
    valid(cos);
    assert!(sin.contains(0.) && cos.contains(1.));
    assert!(sin.width() < 0.51 && cos.width() < 0.26);
}

#[test]
fn unsupported_midpoints_and_nonfinite_inputs_are_explicitly_unknown() {
    for input in [
        I::point(16_f64.next_up()).unwrap(),
        I::point(-16_f64.next_up()).unwrap(),
        I::point(17.).unwrap(),
        I::point(f64::INFINITY).unwrap(),
        I::entire(),
    ] {
        assert_eq!(input.sin_cos_outward(), None);
    }
    // 限制的是中点求值范围；巨大对称区间仍可安全返回全三角范围。
    let unit = I::new(-1., 1.).unwrap();
    assert_eq!(
        I::new(-1e300, 1e300).unwrap().sin_cos_outward(),
        Some((unit, unit))
    );
}
