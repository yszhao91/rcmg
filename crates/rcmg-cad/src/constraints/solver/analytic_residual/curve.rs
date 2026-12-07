//! 可微曲线宿主接入；数据直接消费Core XYZ和Curve Jet，数学Owner归集继续按原队列。
use super::geometry::{EntityState, normalize};
use crate::constraints::solver::ConstraintError;
use crate::constraints::types::{EntityId, GeometricEntity};
use alloc::vec::Vec;
use core::f64::consts::TAU;
use core::ops::{Add, Mul, Sub};
use rcmg_calculus::DifferentiableScalar;
use rcmg_core::XYZ;
use rcmg_curve::CurveControl;
use rcmg_curve::CurveJet;
use rcmg_curve::ParametricCurve;
mod circular;
mod control;
mod domain;
mod evaluation;
mod sampling;
mod spline;
use circular::{circular_point, circular_span, directed_span};
use control::constant_vector;
pub(super) use control::control_point;
use domain::{curve, domain, normalized_parameter};
use evaluation::{lerp, point_at};
pub(super) use sampling::{length, sample};
use spline::{de_casteljau, rational_bspline, rational_quadratic};

#[cfg(test)]
mod spline_tests;
