//! 独立Python Fraction金值与排列/2幂尺度；不靠同一robust后端互相证明。
use rcmg_geometry::{PredicateSign, incircle_sign};

fn sign(value: PredicateSign) -> i8 {
    match value {
        PredicateSign::Negative => -1,
        PredicateSign::Zero => 0,
        PredicateSign::Positive => 1,
    }
}
#[test]
fn exact_fraction_oracle_survives_all_permutations_and_safe_power_scales() {
    let mut count = 0;
    for line in include_str!("data/incircle_fraction.csv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields = line.split(',').collect::<Vec<_>>();
        assert_eq!(fields.len(), 9);
        let points = core::array::from_fn::<_, 4, _>(|i| {
            core::array::from_fn::<_, 2, _>(|j| {
                f64::from_bits(u64::from_str_radix(fields[2 * i + j], 16).unwrap())
            })
        });
        let expected = fields[8].parse::<i8>().unwrap();
        for exponent in [-400, 0, 400] {
            let p = points.map(|point| point.map(|value| value * 2f64.powi(exponent)));
            for a in 0..4 {
                for b in 0..4 {
                    for c in 0..4 {
                        for d in 0..4 {
                            let indices = [a, b, c, d];
                            if (0..4).any(|i| (i + 1..4).any(|j| indices[i] == indices[j])) {
                                continue;
                            }
                            let inversions = (0..4)
                                .map(|i| (i + 1..4).filter(|&j| indices[i] > indices[j]).count())
                                .sum::<usize>();
                            let parity = if inversions.is_multiple_of(2) { 1 } else { -1 };
                            assert_eq!(
                                sign(incircle_sign(p[a], p[b], p[c], p[d]).unwrap().sign),
                                expected * parity,
                                "fixture{count} exponent{exponent} permutation{indices:?}"
                            );
                        }
                    }
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 175);
}
#[test]
fn ordinary_filter_and_exact_cocircular_branch_are_distinct() {
    let inside = incircle_sign([1., 0.], [0., 1.], [-1., 0.], [0., 0.]).unwrap();
    assert_eq!(inside.sign, PredicateSign::Positive);
    assert!(!inside.used_exact_path);
    let boundary = incircle_sign([1., 0.], [0., 1.], [-1., 0.], [0., -1.]).unwrap();
    assert_eq!(boundary.sign, PredicateSign::Zero);
    assert!(boundary.used_exact_path);
}
