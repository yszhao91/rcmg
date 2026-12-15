//! 几何约束求解器的模块化公共入口。

extern crate alloc;

mod analysis;
mod analytic_residual;
mod conflict;
mod curve_residual;
mod diagnostics;
mod dimensional_residual;
mod dimension_edits;
mod engine;
mod graph;
mod guidance;
mod guided_engine;
mod hierarchical_objective;
mod model;
mod objective;
mod problem;
mod region_results;
mod relation_residual;
mod residual;
mod residual_geometry;
mod scaling;
mod structural_analysis;
mod structural_diagnostics;
mod workspace;

pub use diagnostics::{
    ConflictAnalysisObjective, ConflictAnalysisOptions, ConstraintConflictAnalysis,
    ConstraintConflictStatus, ConstraintRankContribution, ConstraintRedundancyAnalysis,
    ConstraintResidual, DOFAnalysis, HessianDiagnostic, JacobianDegradationReason,
    JacobianDiagnostic, JacobianEvaluationSource, RegionConflictDiagnostic, RegionDiagnostic,
};
pub use graph::{ConstraintGraph, ConstraintGraphEditError, ConstraintRegion};
pub use guidance::{TransientGoalResidual, TransientSolveGoal};
pub use model::{
    ConstraintError, ConstraintSolver, DEFAULT_FEASIBILITY_TOLERANCE, DOFStatus,
    RegionSolveResult, SolveResult, SolverParams,
};
pub use rcmg_optim::least_squares::{
    HessianEvaluationSource, LeastSquaresMethod as SolverMethod, TerminationReason,
};
pub use rcmg_optim::solver_policy::{SolveIntent, SolverSelectionReason};
pub use structural_diagnostics::{
    ConstraintStructuralDecomposition, ConstraintStructuralDof, ConstraintStructuralEquation,
    ConstraintStructuralPartition,
};
pub use workspace::ConstraintSolveWorkspace;

#[cfg(test)]
mod feasibility_tests;
#[cfg(test)]
mod guidance_tests;
#[cfg(test)]
mod hierarchical_guidance_tests;
#[cfg(test)]
mod tests;
