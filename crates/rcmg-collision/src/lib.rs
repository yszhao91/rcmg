//! # RCMG Collision
//!
//! 碰撞检测算法库。
//!
//! ## 功能
//!
//! - GJK 算法（Gilbert-Johnson-Keerthi）
//! - EPA 算法（Expanding Polytope Algorithm）
//! - SAT 算法（Separating Axis Theorem）
//! - CCD 算法（Continuous Collision Detection）
//! - 基于 `rcmg-spatial` 空间索引的干涉与间隙分析

#![no_std]

extern crate alloc;

pub mod broad_phase;
pub mod ccd;
pub mod contact_manifold;
pub mod epa;
pub mod gjk;
pub mod interference;
pub mod sat;
pub mod triangle;

pub use broad_phase::{
    BroadPhaseError, BroadPhasePair, SweepAndPruneOptions, sweep_and_prune_pairs,
};
pub use ccd::{TimeOfImpact, aabb_aabb_ccd, ray_sphere_ccd, sphere_sphere_ccd};
pub use contact_manifold::{
    ContactManifold, ContactPoint, aabb_aabb_manifold, sphere_sphere_manifold,
};
pub use epa::{EPA, PenetrationInfo};
pub use gjk::{GJK, GjkError, GjkOptions, GjkReport, GjkStatus, GjkStopReason, SupportFunction};
pub use sat::{Polygon2D, Rectangle, SAT, SATResult};
pub use triangle::{TriangleIntersection, triangle_triangle_intersect};
