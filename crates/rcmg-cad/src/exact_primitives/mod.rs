//! 通用解析基本体到权威精确 B-Rep 的构造入口。

mod prismatic;
mod profile;
mod revolved;
mod types;

pub use types::{ExactPrimitiveError, ExactPrimitiveFrame, ExactPrimitiveOptions};

/// 无状态精确基本体工厂；所有结果都经过拓扑校验。
pub struct ExactPrimitiveFactory;

#[cfg(test)]
mod tests;
