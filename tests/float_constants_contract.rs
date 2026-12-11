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

#[test]
fn common_real_expression_is_the_original_traits_owner_in_root_and_core() {
    fn expression<T: rcmg::core::DifferentiableScalar + rcmg_core::FloatScalar>(x: T) -> T {
        // FloatScalar继承原共同接口；若各自重新声明sqrt/中点，此处会产生歧义。
        x.midpoint(x).sqrt()
    }
    assert_eq!(expression(4.0_f32), 2.0);
    assert_eq!(expression(4.0_f64), 2.0);
    assert_eq!(
        implementation_surface_owner("DifferentiableScalar"),
        Some("rcmg-traits")
    );
    assert_eq!(
        implementation_surface_owner("FrozenNurbsView"),
        Some("rcmg-curve")
    );
    let native = <f64 as rcmg::core::DifferentiableScalar>::constant(1e8 + 0.125);
    assert_eq!(native, 1e8 + 0.125);
}
