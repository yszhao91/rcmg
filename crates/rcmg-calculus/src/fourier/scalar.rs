//! 对外只有RCMG的浮点精度合同，后端约束在私有模块中组合。
use rcmg_core::FloatScalar;

/// 当前Fourier计划支持的浮点标量：f32或f64。
///
/// 使用Rust类型系统拒绝整数，不能用后端宽泛数值trait静默接受整数FFT。
/// ```compile_fail
/// use rcmg_calculus::fourier::{FftDirection,FourierBudget,FourierPlan};
/// let _ = FourierPlan::<i32>::new(8,FftDirection::Forward,FourierBudget::default());
/// ```
pub trait FourierScalar: FloatScalar + sealed::Backend {}
impl FourierScalar for f32 {}
impl FourierScalar for f64 {}

mod sealed {
    /// 仅本模块实现的后端数值要求，外部不能据此扩展未验证精度。
    pub trait Backend: rustfft::FftNum {}
    impl Backend for f32 {}
    impl Backend for f64 {}
}
