//! 动态松散二维 Quadtree。
//!
//! 只保存稳定 ID 与 `Box2` 派生范围，适用于草图、工程图、框选和二维分析。

mod index;
mod node;
mod query;
mod types;

pub use index::QuadtreeIndex;
pub use types::{QuadtreeError, QuadtreeOptions};
