//! 持有 f32 数据的 CPU 张量计算。
//!
//! [`Tensor`] 保存行主序数据、形状和步幅，提供索引、同形算术、
//! 轴归约、二维转置/矩阵乘法及分配型广播。
//! reshape、转置和广播返回拥有数据的新对象，不是零拷贝视图。
//! `gpu` 当前为空 feature，没有设备执行后端；形状/分配及非法轴
//! 也没有统一 Result 合同，不能假定完整 NumPy 语义。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;
mod types;
pub use types::{Shape, Tensor};

mod arithmetic;
mod matrix;
mod reduction;
mod storage;

#[cfg(test)]
mod tests;
