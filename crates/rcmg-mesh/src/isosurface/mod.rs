//! 规则标量网格的经典 Marching Cubes；所有领域共用此提取正文。
//!
//! 采用完整 256 项经典表，不是 MC33。共享边/端点使用相同索引，但经典表在
//! 鞍形面及内部歧义处不保证三线性场拓扑，也不保证任意输入网格闭合流形。
//! 需要工程拓扑认证的消费者不能把本接口当作精确实体布尔或拓扑证书。
mod cache;
mod extraction;
mod table;
#[cfg(test)]
mod tests;
mod types;
mod validation;

pub use extraction::marching_cubes;
pub use types::{IsosurfaceError, IsosurfaceLimits, IsosurfaceOptions, ScalarGrid};
