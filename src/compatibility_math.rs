//! 旧版 `rcmg::math` 兼容门面。
//!
//! 新代码应使用 `rcmg::numerics`，本模块不得新增独有能力。

pub use crate::numerics::{calculus, linalg, optimization, scalar, stats, tensor};
