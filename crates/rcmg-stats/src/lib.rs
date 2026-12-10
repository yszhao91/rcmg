//! f32 概率分布与采样估计。
//!
//! [`Normal`]、[`Uniform`]、[`Poisson`] 提供分布计算和外部样本转换；
//! [`MonteCarlo`]、[`ImportanceSampling`] 消费调用方提供的样本/权重。
//! 本库没有随机数发生器、t/卡方检验或通用协方差接口。
//! 现有便捷入口未统一校验全部有限性、空样本与权重长度，
//! 调用方须遵守具体方法的输入和数值范围合同。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

mod sobol;
pub use sobol::Sobol2;

mod distributions;
pub use distributions::{ImportanceSampling, MonteCarlo, Normal, Poisson, Uniform};
#[cfg(test)]
mod tests;
