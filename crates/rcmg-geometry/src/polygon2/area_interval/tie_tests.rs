//! 原Source4..7完整f32 Line的精确面积；真实有理交点碎片归约仍由原17V门决定。
use crate::{LineAreaError, oriented_line_area_exact_f32, oriented_line_area_interval};
use rcmg_scalar::{Expansion64 as E, Interval64 as I, round_interval_f32_with_cmp};

fn original() -> [[f32; 2]; 4] {
    [
        [3212836860, 3204448240],
        [1065353218, 3204448256],
        [1065353218, 1056964616],
        [3212836864, 1056964616],
    ]
    .map(|p| p.map(f32::from_bits))
}
fn segments(p: &[[f32; 2]]) -> impl Iterator<Item = ([f32; 2], [f32; 2])> + '_ {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()]))
}
fn report(p: &[[f32; 2]]) -> (E, u32) {
    let exact = oriented_line_area_exact_f32(segments(p)).unwrap();
    let bounds = oriented_line_area_interval(segments(p).map(|(a, b)| {
        (
            a.map(|v| I::point(f64::from(v)).unwrap()),
            b.map(|v| I::point(f64::from(v)).unwrap()),
        )
    }))
    .unwrap();
    let rounded =
        round_interval_f32_with_cmp(bounds, |q| Ok(exact.sub(&E::scalar(q)).sign().cmp(&0)))
            .unwrap();
    (exact, rounded.to_bits())
}

#[test]
fn original_old_rectangle_exact_area_and_even_report_survive_reversal_and_start() {
    let original = original();
    let expected = 16777221. / 8388608.;
    for start in 0..4 {
        let p = core::array::from_fn::<_, 4, _>(|i| original[(i + start) % 4]);
        let (exact, bits) = report(&p);
        assert_eq!(exact.sub(&E::scalar(expected)).sign(), 0);
        assert_eq!(bits, 1073741826);
        let reversed = [p[3], p[2], p[1], p[0]];
        let (exact, bits) = report(&reversed);
        assert_eq!(exact.sub(&E::scalar(-expected)).sign(), 0);
        assert_eq!(bits, 3221225474);
    }
}

#[test]
fn exact_representable_line_splits_and_power_of_two_scale_keep_area() {
    let p = original();
    let original_area = oriented_line_area_exact_f32(segments(&p)).unwrap();
    let mut pieces = Vec::new();
    for (a, b) in segments(&p) {
        let mid64 = core::array::from_fn::<_, 2, _>(|i| (f64::from(a[i]) + f64::from(b[i])) / 2.);
        let mid = mid64.map(|v| v as f32);
        assert_eq!(
            mid.map(f64::from),
            mid64,
            "本核用例只许可表示的真直线中点，非RN替代有理交点"
        );
        pieces.extend([(a, mid), (mid, b)]);
    }
    let split_area = oriented_line_area_exact_f32(pieces).unwrap();
    assert_eq!(split_area.sub(&original_area).sign(), 0);
    let s = 2_f32.powi(-10);
    let scaled = p.map(|p| p.map(|v| v * s));
    let area = oriented_line_area_exact_f32(segments(&scaled)).unwrap();
    let expected = (16777221. / 8388608.) * f64::from(s).powi(2);
    assert_eq!(area.sub(&E::scalar(expected)).sign(), 0);
    assert!(matches!(
        oriented_line_area_exact_f32([([f32::NAN, 0.], [0., 1.])]),
        Err(LineAreaError::NonFiniteInput)
    ));
}
