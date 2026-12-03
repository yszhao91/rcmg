//! 几何约束求解器模块
//!
//! 提供参数化建模的约束求解功能
//!
//! # 功能
//! - 几何约束类型定义（距离、角度、平行、垂直等）
//! - 约束求解器（Levenberg-Marquardt 算法）
//! - 2D 草图约束求解
//! - 自由度分析
//!
//! # 示例
//! ```
//! use rcmg_cad::constraints::*;
//! use rcmg_core::XYZ;
//!
//! // 创建约束求解器
//! let mut solver = ConstraintSolver::new();
//!
//! // 添加两个点
//! let p1 = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
//! let p2 = solver.add_entity(GeometricEntity::Point(XYZ::new(1.0, 0.0, 0.0)));
//!
//! // 固定第一个点
//! solver.fix_entity(p1);
//!
//! // 添加距离约束
//! solver.add_constraint(Constraint::Distance {
//!     entity_a: p1,
//!     entity_b: p2,
//!     distance: 2.0,
//! }).unwrap();
//!
//! // 求解
//! let result = solver.solve().unwrap();
//! ```

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod sketch;
pub mod measurement;
pub mod solver;
pub mod types;

pub use sketch::{Sketch, SketchEntity, SketchError, SketchPlane};
pub use solver::{
    ConstraintError, ConstraintGraph, ConstraintGraphEditError, ConstraintRegion,
    ConstraintResidual, ConstraintSolver,
    DOFAnalysis, DOFStatus, JacobianDegradationReason, JacobianDiagnostic,
    JacobianEvaluationSource, RegionSolveResult, SolveResult, SolverMethod, SolverParams,
    TerminationReason,
};
pub use types::{
    AngleBranch, ClosedCurveSegment, Constraint, ConstraintAxis, ContinuityOrder, CurveControl, CurveEditError,
    DistanceSide,
    CurveIntersection, CurveJet, CurveOffsetApproximation, CurveParameter, EntityId,
    GeometricEntity, LineParameterDomain, ParametricCurve, TangentAlignment, TangentMode,
};
