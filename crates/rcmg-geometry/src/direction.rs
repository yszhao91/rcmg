//! 方向向量（Direction）- 归一化的单位向量
//!
//! 在几何计算中，方向向量是归一化的单位向量，用于表示方向而不包含长度信息。

#[cfg(feature = "serde")]
#[macro_use]
mod serde_unit;

mod direction2;
mod direction3;

pub use direction2::Direction2;
pub use direction3::Direction3;

#[cfg(test)]
mod tests;
