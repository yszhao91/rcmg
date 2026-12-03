//! 装配树兼容视图。
//!
//! 该模块保留现有树 API；定义对象复用和 occurrence DAG 在独立层实现，不把共享
//! 定义复制进树节点。

mod edit;
mod model;
mod transform;
mod traversal;
mod types;

pub use model::AssemblyTree;
pub use types::{AssemblyNode, NodeId, TreeError, TreePath};

#[cfg(test)]
mod tests;
