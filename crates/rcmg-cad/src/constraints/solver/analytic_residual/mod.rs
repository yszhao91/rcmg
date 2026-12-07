//! 解析约束接入装配；原规范数据与领域残差分开。
use core::ops::{Add, Mul, Sub};
use rcmg_core::XYZ;

mod curve;
mod curve_constraints;
mod geometry;

use alloc::vec::Vec;
use rcmg_calculus::DifferentiableScalar;

use super::ConstraintError;
use crate::constraints::types::{Constraint, ConstraintAxis, GeometricEntity, TangentMode};
use geometry::{EntityState, branch_angle, distance, normalize, point_line_distance, reflect};

mod distance_constraints;
mod evaluation;
mod helpers;
mod incidence_constraints;
mod orientation_constraints;
mod residuals;
mod size_constraints;
mod tangent_constraints;

pub(super) use evaluation::{all, supports_all};
use helpers::{side_distance, tangent};
use residuals::one;

#[cfg(test)]
mod canonical_data_tests;
