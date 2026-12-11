//! 概率分布、采样估计与确定性低差异序列。
//!
//! [`Normal`]、[`Uniform`]、[`Poisson`] 提供分布计算和外部样本转换；
//! [`MonteCarlo`]、[`ImportanceSampling`] 消费调用方提供的样本/权重。
//! [`low_discrepancy`] 提供f64单位域采样，来源序号和非法输入有明确合同。
//! 本库没有随机数发生器、t/卡方检验或通用协方差接口。
//! Monte Carlo圆周率估计已检查输入/预算/取消；其它分布和重要性估计仍未统一校验，
//! 调用方须遵守具体方法的输入和数值范围合同。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod low_discrepancy;
pub use low_discrepancy::Sobol2;

mod distributions;
pub use distributions::{ImportanceSampling, Normal, Poisson, Uniform};
mod monte_carlo;
pub use monte_carlo::{EstimationError, MonteCarlo};
#[cfg(test)]
mod tests;
