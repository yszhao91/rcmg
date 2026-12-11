//! 扁平草图状态上的可微解析几何原语。
use core::ops::{Add, Mul, Sub};
use rcmg_core::XYZ;

use rcmg_traits::DifferentiableScalar;

mod state;
pub(super) use state::EntityState;

pub(super) fn normalize<S: DifferentiableScalar>(value: XYZ<S>) -> XYZ<S> {
    let length = value.clone().length_squared().sqrt();
    if length.value() <= 1.0e-8 {
        XYZ::new(S::constant(1.0), S::constant(0.0), S::constant(0.0))
    } else {
        value.mul(S::constant(1.0) / length)
    }
}

pub(super) fn distance<S: DifferentiableScalar>(left: XYZ<S>, right: XYZ<S>) -> S {
    left.sub(right).length_squared().sqrt()
}

pub(super) fn direction_angle<S: DifferentiableScalar>(left: XYZ<S>, right: XYZ<S>) -> S {
    let left = normalize(left);
    let right = normalize(right);
    left.clone()
        .cross(right.clone())
        .length_squared()
        .sqrt()
        .atan2(left.dot(right))
}

pub(super) fn branch_angle<S: DifferentiableScalar>(
    left: XYZ<S>,
    right: XYZ<S>,
    normal: XYZ<S>,
    branch: crate::constraints::AngleBranch,
) -> S {
    use crate::constraints::AngleBranch;
    let minor = direction_angle(left.clone(), right.clone());
    match branch {
        AngleBranch::Minor => minor,
        AngleBranch::Reflex => S::constant(core::f64::consts::TAU) - minor,
        AngleBranch::CounterClockwise => oriented_angle(left, right, normal),
        AngleBranch::Clockwise => oriented_angle(right, left, normal),
    }
}

fn oriented_angle<S: DifferentiableScalar>(left: XYZ<S>, right: XYZ<S>, normal: XYZ<S>) -> S {
    let left = normalize(left);
    let right = normalize(right);
    let normal = normalize(normal);
    let mut angle = normal
        .dot(left.clone().cross(right.clone()))
        .atan2(left.dot(right));
    if angle.value() < 0.0 {
        angle = angle + S::constant(core::f64::consts::TAU);
    }
    angle
}

pub(super) fn point_line_distance<S: DifferentiableScalar>(
    point: XYZ<S>,
    start: XYZ<S>,
    end: XYZ<S>,
) -> S {
    let direction = end.sub(start.clone());
    let length = direction.clone().length_squared().sqrt();
    if length.value() <= 1.0e-8 {
        point.sub(start).length_squared().sqrt()
    } else {
        point.sub(start).cross(direction).length_squared().sqrt() / length
    }
}

pub(super) fn reflect<S: DifferentiableScalar>(
    point: XYZ<S>,
    start: XYZ<S>,
    end: XYZ<S>,
) -> XYZ<S> {
    let axis = end.sub(start.clone());
    let denominator = axis.clone().length_squared();
    if denominator.value() <= 1.0e-8 {
        return start.mul(S::constant(2.0)).sub(point);
    }
    let factor = point.clone().sub(start.clone()).dot(axis.clone()) / denominator;
    start.add(axis.mul(factor)).mul(S::constant(2.0)).sub(point)
}
