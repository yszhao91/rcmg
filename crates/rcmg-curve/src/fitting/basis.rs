//! 拟合专用节点策略；求值统一借用曲线的公共局部基函数。
use crate::spline_basis::{knot_span, local_basis};
use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, reduction::sum};

/// 稠密设计矩阵的一行；公共内核仍只计算活动的degree+1项。
pub(super) fn row<T: FloatScalar>(knots: &[T], degree: usize, count: usize, t: T) -> Vec<T> {
    let span = knot_span(count, degree, knots, t);
    let local = local_basis(span, degree, knots, t);
    let mut values = vec![T::zero(); count];
    values[span - degree..=span].copy_from_slice(&local);
    values
}

/// 固定拟合空间的开放均匀节点；count=degree+1时即为Bezier基。
pub(super) fn uniform_knots<T: FloatScalar>(count: usize, degree: usize) -> Vec<T> {
    let mut knots = vec![T::zero(); count + degree + 1];
    for index in 1..count - degree {
        knots[degree + index] = T::from_f32(index as f32) / T::from_f32((count - degree) as f32);
    }
    knots[count..].fill(T::one());
    knots
}

/// 全局插值使用参数平均节点，不能把非均匀弦长参数套进均匀节点。
pub(super) fn interpolation_knots<T: FloatScalar>(parameters: &[T], degree: usize) -> Vec<T> {
    let count = parameters.len();
    let mut knots = vec![T::zero(); count + degree + 1];
    let divisor = T::from_f32(degree as f32);
    for index in 1..count - degree {
        knots[degree + index] = sum(parameters[index..index + degree].iter().copied()) / divisor;
    }
    knots[count..].fill(T::one());
    knots
}
