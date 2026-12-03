//! Constraint solvers

pub mod conflict_isolation;
pub mod conflict_repair;
pub mod grouped_rank;
pub mod jacobian;
pub mod minimum_conflict;
pub mod overconstraint;
pub mod pgs;
pub mod pgs_v2;
pub mod priority;

pub use conflict_isolation::{
    isolate_subset_minimal_conflict, ConflictIsolationError, ConflictIsolationOptions,
    ConflictIsolationReport, ConflictIsolationStatus, ConstraintSubsetFeasibility,
};
pub use conflict_repair::{
    plan_minimum_cost_conflict_repair, ConflictRepairError, ConflictRepairOptions,
    ConflictRepairReport, ConflictRepairStatus,
};
pub use grouped_rank::{
    analyze_grouped_constraint_rank, ConstraintGroupRankContribution, ConstraintRowGroup,
    GroupedConstraintRankAnalysis, GroupedRankAnalysisError, GroupedRankAnalysisOptions,
};
pub use minimum_conflict::{
    isolate_minimum_cardinality_conflict, MinimumConflictIsolationReport,
    MinimumConflictIsolationStatus,
};
pub use overconstraint::{
    ConstraintSystemAnalysis, ConstraintSystemDetector, RankAnalysisMethod, SVDResult,
};
pub use pgs::{BodyState, PGSSolver};
pub use pgs_v2::PGSSolverV2;
/// 统一刚体顺序冲量求解器的规范名称。
pub type SequentialImpulseSolver = PGSSolverV2;
pub use priority::{LayeredSolveConfig, LayeredSolveStrategy, PriorityManager};
