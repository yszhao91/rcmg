//! 共享浮点常量合同；Core和Scalar直接消费同一Owner。

/// 按实现类型的原生精度提供无量纲数学常量。
///
/// π/τ用于弧度角，e用于自然指数；它们不是长度、面积或领域容差。
/// 自定义浮点后端须以自身精度定义常量，不得先经f32舍入再提升。
///
/// ```
/// use rcmg_traits::FloatConstants;
/// fn one_turn<T: FloatConstants>() -> T { T::TAU }
/// assert_eq!(one_turn::<f64>(), core::f64::consts::TAU);
/// ```
pub trait FloatConstants: Copy {
    /// π，一周角的一半。
    const PI: Self;
    /// τ = 2π，一周角。
    const TAU: Self;
    /// 自然对数的底数e。
    const E: Self;
}

impl FloatConstants for f32 {
    const PI: Self = core::f32::consts::PI;
    const TAU: Self = core::f32::consts::TAU;
    const E: Self = core::f32::consts::E;
}

impl FloatConstants for f64 {
    const PI: Self = core::f64::consts::PI;
    const TAU: Self = core::f64::consts::TAU;
    const E: Self = core::f64::consts::E;
}
