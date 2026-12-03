//! 网格干涉与间隙分析。
//!
//! 本模块只拥有碰撞领域编排。空间索引的选择、构建和查询统一委托
//! `rcmg-spatial` 的自适应能力门面。

mod checker;
mod clearance;
mod mesh;
mod types;

pub use checker::InterferenceChecker;
pub use clearance::{ClearanceAnalysis, PreparedClearanceSurface};
pub use types::{ClearanceResult, InterferenceResult, SpatialAnalysisError};

#[cfg(test)]
mod tests;
