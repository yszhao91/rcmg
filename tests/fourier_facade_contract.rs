#![cfg(feature = "fft")]
//! 根SDK的归属、功能开关及Scalar到Calculus的直接数据适配。
use rcmg::{
    architecture::{Capability, capability_owner, validate_architecture_registry},
    numerics::{
        calculus::fourier::{FftDirection, FourierBudget, FourierPlan},
        scalar::Complex,
    },
};

#[test]
fn root_facade_uses_one_owner_and_accepts_scalar_complex_without_conversion() {
    validate_architecture_registry().unwrap();
    assert_eq!(
        capability_owner(Capability::FourierTransforms),
        Some("rcmg-calculus")
    );
    let mut samples = [
        Complex::new(1.0_f64, 0.0),
        Complex::new(0., 0.),
        Complex::new(0., 0.),
    ];
    FourierPlan::new(3, FftDirection::Forward, FourierBudget::default())
        .unwrap()
        .process(&mut samples)
        .unwrap();
    assert_eq!(samples, [Complex::new(1., 0.); 3]);
}
