//! 圆角与倒角轮廓构造。
//!
//! 本模块只提供稳定公共入口。参数模型、向量运算、过渡曲线和多边形处理分别位于独立
//! 子模块，避免几何策略与 API 类型耦合。

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod blend;
mod math;
mod model;
mod polygon;
mod profile;

pub use model::{FilletError, FilletParams, FilletType};
pub use polygon::fillet_polygon;
pub use profile::fillet_edge;

#[cfg(test)]
#[path = "fillet/tests.rs"]
mod tests;
