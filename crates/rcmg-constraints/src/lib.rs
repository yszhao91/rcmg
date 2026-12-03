//! Constraint system for RCMG
//!
//! This module provides constraint definitions and solvers for:
//! - Geometric constraints (CAD assembly)
//! - Kinematic constraints (joints, articulated bodies)
//! - Contact constraints (collision response, friction)
//!
//! # Architecture
//!
//! ```text
//! Constraint System
//! ├── Unified Constraint (constraint.rs)
//! │   ├── Multi-body support
//! │   ├── Priority system
//! │   ├── Soft constraints
//! │   └── Force limits
//! │
//! ├── Geometric Constraints (geometric.rs)
//! │   ├── Point on plane/line
//! │   ├── Distance constraints
//! │   ├── Angle constraints
//! │   └── Parallel/perpendicular
//! │
//! ├── Kinematic Constraints (kinematic.rs)
//! │   ├── Hinge joint
//! │   ├── Prismatic joint
//! │   ├── Ball-socket joint
//! │   └── Fixed joint
//! │
//! ├── Contact Constraints (contact.rs)
//! │   ├── Contact points
//! │   ├── Friction
//! │   └── Restitution
//! │
//! └── Solvers (solver/)
//!     ├── PGS (Projected Gauss-Seidel)
//!     ├── Jacobian computation
//!     └── Constraint violation
//! ```
//!
//! # Example
//!
//! ```rust
//! use rcmg_constraints::constraint::{Constraint, ConstraintType};
//! use rcmg_constraints::kinematic::JointType;
//! use rcmg_core::{XYZ, Quat};
//!
//! // Create a hinge joint constraint
//! let constraint = Constraint::new(
//!     1,
//!     ConstraintType::Joint {
//!         joint_type: JointType::Hinge {
//!             axis: XYZ::new(0.0, 1.0, 0.0),
//!             angle_limits: Some((-1.57, 1.57)),
//!         },
//!         anchor_a: XYZ::new(0.0, 0.0, 0.0),
//!         anchor_b: XYZ::new(0.0, 0.0, 0.0),
//!         ref_orientation_a: Quat::IDENTITY,
//!         ref_orientation_b: Quat::IDENTITY,
//!     },
//!     vec![0, 1],
//! );
//! ```

extern crate alloc;

pub mod complementarity;
pub mod constraint;
pub mod contact;
pub mod friction;
pub mod geometric;
pub mod inertia;
pub mod kinematic;
pub mod legacy;
pub mod region_solver;
pub mod solver;
pub mod structure;

pub use complementarity::{
    solve_bounded_lcp, BoundedLcpError, BoundedLcpProblem, BoundedLcpSolution,
    ProjectedGaussSeidelOptions,
};
pub use constraint::{Constraint, ConstraintType, SolverConfig};
pub use contact::{ContactConstraint, ContactPoint};
pub use friction::{CoulombFriction, FrictionCoefficients};
pub use geometric::GeometricConstraint;
pub use inertia::{InertiaTensor, RigidBodyState};
pub use kinematic::{JointConstraint, JointType};
pub use region_solver::{
    solve_constraint_region, solve_constraint_region_with_workspace, RegionCommitPolicy,
    RegionConstraintProblem, RegionSolveError, RegionSolveOptions, RegionSolveReport,
    RegionSolveWorkspace,
};
pub use structure::{
    decompose_incidence_graph, ConstraintBlockSpec, ConstraintIncidenceGraph, ConstraintNodeId,
    ConstraintRegion, ConstraintRegionSnapshot, ConstraintStructureDescriptor,
    ConstraintVariableMatch, DmNodeSet, DulmageMendelsohnDecomposition, IncidenceGraphError,
    JacobianBlockPattern, SparseJacobianPattern, SparseJacobianPatternError, VariableBlockSpec,
    VariableNodeId, CONSTRAINT_LEAF_STRUCTURE_CATALOG, CONSTRAINT_STRUCTURE_CATALOG,
};

// 规范名称强调这是刚体顺序冲量适配，不与通用有界 LCP 的数值 PGS 混淆。
pub use solver::pgs_v2::PGSSolverV2 as SequentialImpulseSolver;

/// 旧规范名称，保留源码兼容；新代码使用 [`SequentialImpulseSolver`]。
pub type PGSSolver = SequentialImpulseSolver;

// 导出旧版求解器（已弃用）
#[deprecated(
    since = "0.2.0",
    note = "Use PGSSolver (v2) instead for better features"
)]
pub use solver::pgs::PGSSolver as PGSSolverLegacy;

// 导出优先级系统
pub use solver::priority::{LayeredSolveStrategy, PriorityLayer, PriorityManager};

pub use solver::conflict_isolation::{
    isolate_subset_minimal_conflict, ConflictIsolationError, ConflictIsolationOptions,
    ConflictIsolationReport, ConflictIsolationStatus, ConstraintSubsetFeasibility,
};
pub use solver::conflict_repair::{
    plan_minimum_cost_conflict_repair, ConflictRepairError, ConflictRepairOptions,
    ConflictRepairReport, ConflictRepairStatus,
};
pub use solver::grouped_rank::{
    analyze_grouped_constraint_rank, ConstraintGroupRankContribution, ConstraintRowGroup,
    GroupedConstraintRankAnalysis, GroupedRankAnalysisError, GroupedRankAnalysisOptions,
};
pub use solver::minimum_conflict::{
    isolate_minimum_cardinality_conflict, MinimumConflictIsolationReport,
    MinimumConflictIsolationStatus,
};
pub use solver::overconstraint::{
    ConstraintSystemAnalysis, ConstraintSystemDetector, RankAnalysisMethod, SVDResult,
};
