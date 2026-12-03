//! RCMG SIMD - SIMD 抽象层
//!
//! x86/x86_64 沿原 SSE 指令路径；其它架构（含 WASM）使用同语义标量回退。
//! 当前不宣称已提供 NEON 或 WASM SIMD 指令加速。
//!
//! # 支持的向量类型
//!
//! ## 浮点类型
//! - [`F32x4`] - 4 个 f32 (128-bit)
//! - [`F64x2`] - 2 个 f64 (128-bit)
//!
//! ## 整数类型
//! - [`I32x4`] - 4 个 i32 (128-bit)
//! - [`U32x4`] - 4 个 u32 (128-bit)

#![no_std]
#![warn(missing_docs)]

mod f32x4;
mod f64x2;
mod i32x4;
#[cfg(any(test, not(any(target_arch = "x86", target_arch = "x86_64"))))]
mod scalar_math;
mod u32x4;

pub use f32x4::F32x4;
pub use f64x2::F64x2;
pub use i32x4::I32x4;
pub use u32x4::U32x4;

#[cfg(test)]
mod tests_f32;
#[cfg(test)]
mod tests_f64;
#[cfg(test)]
mod tests_i32;
#[cfg(test)]
mod tests_sqrt;
#[cfg(test)]
mod tests_u32;
