//! 真实边删除后的面域/边界/壳分量计划；不隐藏边，也不发布半成品。
mod elements;
mod plan;
pub use elements::*;
mod shells;
mod types;
pub(crate) mod walk;
pub use plan::plan_brep_edge_erase;
pub use types::*;
#[cfg(test)]
mod tests;
