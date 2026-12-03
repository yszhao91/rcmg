//! 约束系统秩、冗余与剩余自由度诊断门面。

mod detector;
mod jacobian;
mod model;
mod rank_analysis;

pub use detector::ConstraintSystemDetector;
pub use model::{ConstraintSystemAnalysis, RankAnalysisMethod, SVDResult};

/// 旧名称兼容层。
#[deprecated(note = "Use ConstraintSystemDetector instead")]
pub type OverconstraintDetector = ConstraintSystemDetector;

/// 旧名称兼容层。
#[deprecated(note = "Use ConstraintSystemAnalysis instead")]
pub type OverconstraintAnalysis = ConstraintSystemAnalysis;

#[cfg(test)]
#[path = "overconstraint/tests.rs"]
mod tests;
