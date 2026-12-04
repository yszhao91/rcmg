//! RCMG Scalar - 标量数学函数库
//!
//! 提供标量类型的数学函数特征，包括三角函数、指数对数、幂函数等。
//!
//! # 核心特征
//!
//! - [`Scalar`] - 统一的标量接口（组合所有数学函数）
//! - [`ApproxEq`] - 近似相等比较（容差比较）
//!
//! # 数学函数模块
//!
//! - [`trig`] - 三角函数（sin, cos, tan, asin, acos, atan, atan2）
//! - [`exp_log`] - 指数和对数函数（exp, ln, log2, log10, pow）
//! - [`root`] - 根函数（sqrt, cbrt）
//! - [`round`] - 舍入函数（floor, ceil, round, trunc）
//! - [`sign`] - 符号函数（abs, signum, copysign）
//!
//! # 工具函数
//!
//! - [`is_zero`] - 判断是否接近零
//! - [`clamp`] - 限制值在范围内
//! - [`lerp`] - 线性插值
//! - [`inverse_lerp`] - 反向线性插值
//! - [`remap`] - 范围映射
//!
//! # 示例
//!
//! ```
//! use rcmg_scalar::{Scalar, ApproxEq, Trig, ExpLog, Root};
//!
//! // 使用统一的 Scalar trait
//! fn compute<T: Scalar>(x: T) -> T {
//!     x.sin() + x.sqrt()
//! }
//!
//! let result = compute(2.0_f64);
//!
//! // 使用近似相等比较
//! let a = 0.1 + 0.2;
//! let b = 0.3;
//! assert!(a.approx_eq(&b, 1e-10));
//! ```

#![no_std]
#![warn(missing_docs)]

extern crate alloc;

pub mod approx;
pub mod exp_log;
pub mod expansion;
pub mod interval;
pub mod polynomial;
pub mod root;
pub mod round;
mod round_certified;
pub use round_certified::{F32RoundError, round_interval_f32_with_cmp};
pub mod scalar;
pub mod sign;
pub mod structure_catalog;
pub mod tolerance;
pub mod trig;

pub use approx::{ApproxEq, clamp, inverse_lerp, is_zero, is_zero_default, lerp, remap};
/// 规范复数值；直接采用通用数值类型，实部/虚部同量纲，不依赖FFT或宿主。
pub use num_complex::Complex;
pub use exp_log::ExpLog;
pub use expansion::{Expansion64, expansion_determinant};
pub use interval::{Interval64, IntervalError};
pub use polynomial::{
    ExpansionArithmetic, Polynomial64, PolynomialError, RealRootInterval, RootIsolationOptions,
    RootIsolationReport, RootIsolationTermination, isolate_expansion_roots, isolate_real_roots,
};
pub use root::Root;
pub use round::Round;
pub use scalar::Scalar;
pub use sign::Sign;
pub use tolerance::{Comparison, Tolerance, ToleranceError};
pub use trig::Trig;
