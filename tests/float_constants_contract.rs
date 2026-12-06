//! 跨Owner公共合同：两种标量接口必须继承同一个常量Owner。
use rcmg::architecture::{implementation_surface_owner, validate_implementation_surface_registry};

fn shared_constants<T: rcmg_core::FloatScalar + rcmg_scalar::Scalar>() -> (T, T, T) {
    // 两接口若重新各自声明常量，此处会歧义；公共数据合同必须只有一份。
    (T::PI, T::TAU, T::E)
}

#[test]
fn common_float_constants_have_one_owner_and_keep_native_precision() {
    validate_implementation_surface_registry().expect("公共合同Owner必须唯一且已登记");
    assert_eq!(
        implementation_surface_owner("FloatConstants"),
        Some("rcmg-traits")
    );
    let native64 = shared_constants::<f64>();
    assert_eq!(
        native64,
        (
            core::f64::consts::PI,
            core::f64::consts::TAU,
            core::f64::consts::E
        )
    );
    assert_ne!(native64.0, f64::from(core::f32::consts::PI));
    assert_ne!(native64.1, f64::from(core::f32::consts::TAU));
    let native32 = shared_constants::<f32>();
    assert_eq!(native32.0.to_bits(), core::f32::consts::PI.to_bits());
    assert_eq!(native32.1.to_bits(), core::f32::consts::TAU.to_bits());
    assert_eq!(native32.2.to_bits(), core::f32::consts::E.to_bits());
}
