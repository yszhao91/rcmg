#![cfg(feature = "fft")]
//! 独立解析频谱与直接定义对照，不复制FFT实现。
use rcmg_calculus::fourier::{Complex, FftDirection, FourierBudget, FourierError, FourierPlan};

#[test]
fn arbitrary_lengths_match_the_complex_dft_definition_and_roundtrip() {
    for n in [1, 2, 13, 15, 32] {
        // Scalar规范复数可直接借给Calculus；不经过Xor或后端数据转换。
        let source: Vec<rcmg_scalar::Complex<f64>> = (0..n)
            .map(|i| Complex::new((i as f64 * 0.7).sin(), (i as f64 * 0.3).cos()))
            .collect();
        let expected: Vec<_> = (0..n)
            .map(|k| {
                source
                    .iter()
                    .enumerate()
                    .map(|(j, x)| {
                        let angle = -core::f64::consts::TAU * (j * k) as f64 / n as f64;
                        *x * Complex::new(angle.cos(), angle.sin())
                    })
                    .sum::<Complex<f64>>()
            })
            .collect();
        let mut values = source.clone();
        let mut forward =
            FourierPlan::new(n, FftDirection::Forward, FourierBudget::default()).unwrap();
        forward.process(&mut values).unwrap();
        for (actual, want) in values.iter().zip(&expected) {
            assert!(
                (*actual - *want).norm() < 1e-11,
                "n={n}: {actual:?} != {want:?}"
            );
        }
        FourierPlan::new(n, FftDirection::Inverse, FourierBudget::default())
            .unwrap()
            .process(&mut values)
            .unwrap();
        for (actual, want) in values.iter().zip(source) {
            assert!((*actual / n as f64 - want).norm() < 1e-12);
        }
    }
}

#[test]
fn f32_impulse_has_unit_amplitude_at_every_frequency() {
    let mut values = vec![Complex::new(0.0_f32, 0.0); 17];
    values[0].re = 1.0;
    FourierPlan::new(17, FftDirection::Forward, FourierBudget::default())
        .unwrap()
        .process(&mut values)
        .unwrap();
    for value in values {
        assert!((value - Complex::new(1.0, 0.0)).norm() < 2e-6);
    }
}

#[test]
fn admission_rejects_zero_budget_and_wrong_length_before_mutation() {
    assert!(matches!(
        FourierPlan::<f64>::new(
            usize::MAX,
            FftDirection::Forward,
            FourierBudget {
                max_len: usize::MAX,
                max_scratch_len: usize::MAX
            }
        ),
        Err(FourierError::LengthNotRepresentable)
    ));
    assert!(matches!(
        FourierPlan::<f64>::new(0, FftDirection::Forward, FourierBudget::default()),
        Err(FourierError::EmptyTransform)
    ));
    let budget = FourierBudget {
        max_len: 8,
        max_scratch_len: 32,
    };
    assert!(matches!(
        FourierPlan::<f64>::new(9, FftDirection::Forward, budget),
        Err(FourierError::BudgetExceeded)
    ));
    let mut plan = FourierPlan::<f64>::new(8, FftDirection::Forward, budget).unwrap();
    let mut input = vec![Complex::new(1.0, 2.0); 7];
    assert_eq!(plan.process(&mut input), Err(FourierError::LengthMismatch));
    assert_eq!(input, vec![Complex::new(1.0, 2.0); 7]);
}
