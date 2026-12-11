//! RCMG Traits - 核心 Trait 体系
//!
//! 定义 RCMG 生态系统的核心 trait 抽象，提供统一的接口，支持泛型编程和多态。
//!
//! # 核心 Trait 模块
//!
//! - [`num`] - 数值 traits（Zero, One, Num, FloatConstants）
//! - [`vector`] - 向量 traits（VectorSpace, InnerProduct, CrossProduct）
//! - [`matrix`] - 矩阵 traits（Matrix, SquareMatrix）
//! - [`geometry`] - 几何 traits（Transform, Interpolate, BoundingVolume）
//! - [`topology`] - 拓扑 traits（Topology, Mesh）
//! - [`optim`] - 优化 traits（Objective, Constraint）
//!
//! # 示例
//!
//! ```
//! use rcmg_traits::{Zero, One, VectorSpace, InnerProduct};
//!
//! // 使用 Zero trait
//! fn is_origin<T: Zero + PartialEq>(point: &T) -> bool {
//!     point.is_zero()
//! }
//!
//! // 使用 VectorSpace trait
//! fn midpoint<V: VectorSpace>(a: &V, b: &V) -> V
//! where
//!     V::Scalar: From<f64>
//! {
//!     let half = V::Scalar::from(0.5);
//!     a.add(b).mul(half)
//! }
//! ```

#![no_std]
#![warn(missing_docs)]

#[cfg(feature = "std")]
extern crate std;

pub mod geometry;
pub mod matrix;
pub mod num;
pub mod optim;
pub mod structure;
pub mod structure_policy;
pub mod topology;
pub mod vector;

pub use geometry::{BoundingVolume, Interpolate, Transform};
pub use matrix::{Matrix, SquareMatrix};
pub use num::{DifferentiableScalar, FloatConstants, Num, One, Zero};
pub use optim::{Constraint, Objective};
pub use structure::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};
pub use structure_policy::{
    CapabilityFirstStructurePolicy, StructureBackendGuarantees, StructureBackendRegistration,
    StructureCompatibility, StructureCompatibilityIssue, StructureDeterminism, StructureDomainId,
    StructureExactness, StructureMemoryModel, StructureRequirement, StructureScenarioAdapter,
    StructureSelectionPolicy, structure_domain_for_family_id,
};
pub use topology::{Mesh, Topology};
pub use vector::{CrossProduct, InnerProduct, VectorSpace};
