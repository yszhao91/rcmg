//! 已废弃公共名称的显式兼容边界。
//!
//! 新代码应直接使用 crate 根导出的现行名称。该模块只保留旧源码名称，
//! 不承载求解、分析或装配逻辑。

/// [`crate::ConstraintSystemAnalysis`] 的旧名称。
#[deprecated(note = "Use rcmg_constraints::ConstraintSystemAnalysis instead")]
pub type OverconstraintAnalysis = crate::ConstraintSystemAnalysis;

/// [`crate::ConstraintSystemDetector`] 的旧名称。
#[deprecated(note = "Use rcmg_constraints::ConstraintSystemDetector instead")]
pub type OverconstraintDetector = crate::ConstraintSystemDetector;
