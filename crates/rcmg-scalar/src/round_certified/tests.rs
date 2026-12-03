//! 独立共享裁决合同：真实旧环中点、数值零/负下溢和未资格拒绝。
use crate::{F32RoundError as Error, Interval64 as I, round_interval_f32_with_cmp};
use core::cmp::Ordering;

fn round(interval: I, exact: f64) -> Result<f32, Error> {
    round_interval_f32_with_cmp(interval, |q| Ok(exact.partial_cmp(&q).unwrap()))
}

#[test]
fn observed_old_ring_positive_and_negative_midpoints_round_to_even() {
    let exact = 16777221. / 8388608.; // 原Fraction真值，恰由f64精确表示。
    for (lo, hi, truth, bits) in [
        (4611686019769565177, 4611686019769565191, exact, 1073741826),
        (
            13835058056624340999,
            13835058056624340985,
            -exact,
            3221225474,
        ),
    ] {
        let interval = I::new(f64::from_bits(lo), f64::from_bits(hi)).unwrap();
        assert_ne!(
            (interval.lower() as f32).to_bits(),
            (interval.upper() as f32).to_bits()
        );
        assert_eq!(round(interval, truth).unwrap().to_bits(), bits);
        assert_eq!(
            round_interval_f32_with_cmp(interval, |_| Err(Error::Uncertain)),
            Err(Error::Uncertain),
            "不能把oracle拒绝当精确相等"
        );
    }
    assert_eq!(
        round_interval_f32_with_cmp(I::point(1.).unwrap(), |_| -> Result<Ordering, Error> {
            panic!("唯一非零RN快路不应访问精确oracle")
        })
        .unwrap(),
        1.
    );
}

#[test]
fn exact_zero_negative_underflow_overflow_and_nonadjacent_nonzero_are_explicit() {
    assert_eq!(
        round(I::new(-1e-15, 1e-15).unwrap(), 0.).unwrap().to_bits(),
        0
    );
    for (truth, bits) in [(2_f64.powi(-150), 0), (-2_f64.powi(-150), 0x80000000)] {
        assert_eq!(
            round(I::point(truth).unwrap(), truth).unwrap().to_bits(),
            bits
        );
    }
    // Root原±minsub×MAX见证的exact值可被f64无损表达；最窄alpha界已产生非邻native界。
    let positive = 16777215. * 2_f64.powi(-45);
    assert_eq!(
        round(I::new(0., 2_f64.powi(76)).unwrap(), positive),
        Err(Error::Uncertain)
    );
    assert_eq!(
        round(I::new(-2_f64.powi(75), 0.).unwrap(), -positive),
        Err(Error::Uncertain)
    );
    assert_eq!(
        round(I::point(f64::MAX).unwrap(), f64::MAX),
        Err(Error::Uncertain)
    );
    assert_eq!(
        round_interval_f32_with_cmp(I::entire(), |_| -> Result<Ordering, Error> {
            panic!("非finite界必须先拒绝")
        }),
        Err(Error::NonFiniteBounds)
    );
    // 声明端点/同位型常量-0作者bits由原Line Owner提前保留，不能挪进此数值核。
}
