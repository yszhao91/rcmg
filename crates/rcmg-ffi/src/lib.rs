//! 外部语言绑定
//!
//! 提供 RCMG 的外部语言接口：
//! - C ABI（稳定 ABI）
//! - Python（PyO3）
//! - JavaScript（wasm-bindgen，有限几何、矩阵、曲线、空间查询和多项式接口）

#![warn(missing_docs)]

/// C ABI 导出
pub mod c_api;

pub use c_api::{CMat4, CQuat, CVec3, CVec4};

#[cfg(feature = "python")]
mod python;

#[cfg(feature = "python")]
pub use python::*;

/// 浏览器/JavaScript 的有限几何绑定；算法仍由原公共库所有。
#[cfg(feature = "javascript")]
pub mod javascript;
