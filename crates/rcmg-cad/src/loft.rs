//! 弧长对应驱动的离散截面放样。
//!
//! 截面重采样和接缝匹配由 `rcmg-curve` 统一提供，本模块只负责 CAD 参数和网格装配。

mod build;
mod model;

pub use build::{loft, skin_surfaces};
pub use model::{LoftError, LoftParams, LoftResult};

#[cfg(test)]
#[path = "loft/tests.rs"]
mod tests;
