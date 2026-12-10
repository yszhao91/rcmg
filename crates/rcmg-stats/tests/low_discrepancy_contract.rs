//! 独立整数有理数、解析前缀和球面矩检查；不复制生产浮点迭代来断言自身。
use rcmg_stats::low_discrepancy::{
    RadicalInverse, SamplingError, halton2, halton3, hammersley_hemisphere, hammersley2,
};

fn rational_oracle(mut index: u32, base: u32) -> f64 {
    let mut digits = Vec::new();
    while index != 0 {
        digits.push(index % base);
        index /= base;
    }
    let denom = u128::from(base).pow(digits.len() as u32);
    let numerator = digits
        .iter()
        .enumerate()
        .map(|(k, &d)| u128::from(d) * u128::from(base).pow((digits.len() - 1 - k) as u32))
        .sum::<u128>();
    numerator as f64 / denom as f64
}
#[test]
fn illegal_bases_and_nonportable_indices_are_rejected_before_arithmetic() {
    for b in [0, 1] {
        assert_eq!(
            RadicalInverse::new(b).unwrap_err(),
            SamplingError::InvalidBase
        );
    }
    let r = RadicalInverse::new(3).unwrap();
    assert_eq!(r.base(), 3);
    for i in [1_u64 << 32, u64::MAX] {
        assert_eq!(r.sample(i), Err(SamplingError::IndexRange));
        assert_eq!(halton2(i), Err(SamplingError::IndexRange));
        assert_eq!(halton3(i), Err(SamplingError::IndexRange));
    }
}
#[test]
fn radical_inverse_matches_exact_rationals_including_extreme_base_and_index() {
    for base in [2, 3, 5, 7, 31, 257, 65535, 65536, u32::MAX] {
        let r = RadicalInverse::new(base).unwrap();
        for index in [0, 1, 2, 31, 123, 65535, 0xffff_ff00, u32::MAX] {
            let x = r.sample(u64::from(index)).unwrap();
            assert!((0.0..1.).contains(&x), "{base}/{index}: {x}");
            assert!(
                (x - rational_oracle(index, base)).abs() < 8. * f64::EPSILON,
                "{base}/{index}"
            );
            if base == 2 {
                assert_eq!(x, f64::from(index.reverse_bits()) / 4294967296.);
            }
        }
    }
}
#[test]
fn halton_has_known_distinct_bases_and_does_not_claim_sobol_balance() {
    let expected = [
        [0., 0.],
        [0.5, 1. / 3.],
        [0.25, 2. / 3.],
        [0.75, 1. / 9.],
        [0.125, 4. / 9.],
    ];
    for (i, [x, y]) in expected.into_iter().enumerate() {
        let p = halton2(i as u64).unwrap();
        assert_eq!(p.x, x);
        assert!((p.y - y).abs() < 1e-15);
        let q = halton3(i as u64).unwrap();
        assert_eq!(p.x, q.x);
        assert_eq!(p.y, q.y);
        assert!((q.z - i as f64 / 5.).abs() < 1e-15);
    }
}
#[test]
fn hammersley_is_a_checked_finite_set_whose_first_coordinate_depends_on_count() {
    assert_eq!(hammersley2(0, 0), Err(SamplingError::InvalidCount));
    assert_eq!(
        hammersley2(0, (1_u64 << 32) + 1),
        Err(SamplingError::InvalidCount)
    );
    assert_eq!(hammersley2(10, 10), Err(SamplingError::IndexOutsideSet));
    let a = hammersley2(3, 10).unwrap();
    let b = hammersley2(3, 20).unwrap();
    assert_eq!(a.x, 0.3);
    assert_eq!(b.x, 0.15);
    assert_eq!(a.y, b.y);
    let last = hammersley2(u64::from(u32::MAX), 1_u64 << 32).unwrap();
    assert!(last.x < 1. && last.y < 1.);
    assert!(last.x > 0.999999999);
}
#[test]
fn original_hemisphere_projection_keeps_unit_directions_and_uniform_solid_angle_moment() {
    let n = 1024;
    let mut z_sum = 0.;
    for i in 0..n {
        let p = hammersley_hemisphere(i, n).unwrap();
        assert!((p.x * p.x + p.y * p.y + p.z * p.z - 1.).abs() < 8. * f64::EPSILON);
        assert!((0.0..=1.).contains(&p.z));
        z_sum += p.z;
    }
    assert!((z_sum / n as f64 - (0.5 + 0.5 / n as f64)).abs() < 1e-15);
    assert_eq!(
        hammersley_hemisphere(0, 0),
        Err(SamplingError::InvalidCount)
    );
}
