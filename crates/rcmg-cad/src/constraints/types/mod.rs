//! 几何约束与可优化实体的公共数据模型。

#![allow(missing_docs)]

mod constraint;
mod curve_solver;
mod declaration;
mod entity;
mod metadata;
mod policy;
mod remap;
mod validation;

pub use constraint::Constraint;
pub use curve_solver::CurveSolverState;
pub(crate) use curve_solver::{Shape, normal, project_curve_state, weight};
pub use entity::{CurveParameter, GeometricEntity};
pub use policy::{
    AngleBranch, ConstraintAxis, ContinuityOrder, DistanceSide, EntityId, TangentAlignment,
    TangentMode,
};
pub(crate) use remap::remap_constraint;
