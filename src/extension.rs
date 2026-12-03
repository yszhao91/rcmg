//! 旧版领域扩展入口。
//!
//! 新代码应直接使用 [`crate::domain`]。

#[cfg(feature = "ai")]
pub use crate::domain::ai;
#[cfg(feature = "autonomous")]
pub use crate::domain::autonomous;
#[cfg(feature = "bim")]
pub use crate::domain::bim;
#[cfg(feature = "robotics")]
pub use crate::domain::robot;
