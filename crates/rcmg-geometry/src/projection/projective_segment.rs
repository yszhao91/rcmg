//! 屏幕线段参数还原到原三维线段参数；不持有相机、作者、像素半径或业务容差。

/// `screen_fraction`是两个已除clip.w端点间的`[0,1]`参数；clip_w须来自同次投影。
/// 返回原三维线段的`[0,1]`参数，不是曲线native t，也不认证拓扑关系。
/// f32正权重转f64后避免溢出；中间比例无法保持正值时拒绝，不夹成端点。
pub fn perspective_correct_segment_fraction(
    screen_fraction: f64,
    clip_w: [f32; 2],
) -> Result<f64, &'static str> {
    if !screen_fraction.is_finite() || !(0.0..=1.0).contains(&screen_fraction) {
        return Err("屏幕线段参数必须位于有限闭区间");
    }
    if clip_w.iter().any(|w| !w.is_finite() || *w <= 0.) {
        return Err("线段透视权重必须同次有限且为正");
    }
    if screen_fraction == 0. || screen_fraction == 1. || clip_w[0] == clip_w[1] {
        return Ok(screen_fraction);
    }
    let first = (1. - screen_fraction) * f64::from(clip_w[1]);
    let second = screen_fraction * f64::from(clip_w[0]);
    let result = second / (first + second);
    if first <= 0. || second <= 0. || !result.is_finite() || result <= 0. || result >= 1. {
        return Err("透视参数还原超出有限原线段");
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perspective_ratio_uses_independent_exact_rational_examples_not_screen_linear_t() {
        // 深度2、8的端点，屏幕中点对应世界1/5；s=.8才对应世界中点。
        assert_eq!(
            perspective_correct_segment_fraction(0.5, [2., 8.]).unwrap(),
            0.2
        );
        assert_eq!(
            perspective_correct_segment_fraction(0.75, [2., 6.]).unwrap(),
            0.5
        );
        for value in [0., 0.25, 0.5, 1.] {
            assert_eq!(
                perspective_correct_segment_fraction(value, [1., 1.]).unwrap(),
                value
            );
        }
        assert_eq!(
            perspective_correct_segment_fraction(0., [f32::MIN_POSITIVE, f32::MAX]).unwrap(),
            0.
        );
        assert_eq!(
            perspective_correct_segment_fraction(1., [f32::MIN_POSITIVE, f32::MAX]).unwrap(),
            1.
        );
        let tiny =
            perspective_correct_segment_fraction(0.5, [f32::from_bits(1), f32::MAX]).unwrap();
        assert!(tiny > 0. && tiny < 1.);
    }
    #[test]
    fn invalid_screen_or_clip_weight_is_typed_failure_without_clamping() {
        for t in [-0.01, 1.01, f64::NAN, f64::INFINITY] {
            assert!(perspective_correct_segment_fraction(t, [1., 2.]).is_err());
        }
        for w in [[0., 1.], [-1., 1.], [f32::NAN, 1.], [1., f32::INFINITY]] {
            assert!(perspective_correct_segment_fraction(0.5, w).is_err());
        }
    }
}
