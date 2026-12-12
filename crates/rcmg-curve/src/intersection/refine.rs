//! 在当前叶参数域内复用公共最小二乘，不允许跑到另一个叶区的根。
use super::types::{CurveIntersectionError, IntersectionPoint, IntersectionType};
use crate::{operations::Curve, scalar::is_finite};
use rcmg_core::{FloatScalar, XYZ};
use rcmg_optim::{LocalRefinement2Options, LocalRefinementError, solve_bounded_least_squares_2};

pub(super) fn refine<T: FloatScalar>(
    first: &dyn Curve<T>,
    second: &dyn Curve<T>,
    ranges: [(T, T); 2],
    tolerance: T,
    maximum_iterations: usize,
) -> Result<Option<IntersectionPoint<T>>, CurveIntersectionError> {
    refine_impl(
        first,
        second,
        ranges,
        None,
        tolerance,
        maximum_iterations,
        false,
    )
}

/// 提供原生参数种子，复用同一个有界最小二乘和世界残差检查。
/// candidate_only仅用于显式未认证的自交候选：允许存储精度下满足世界误差的点；
/// 其余现有调用保留原内部收敛余量，不能因迁移自交而改变其它查询的候选行为。
pub(crate) fn refine_from_seed<T: FloatScalar>(
    first: &dyn Curve<T>,
    second: &dyn Curve<T>,
    ranges: [(T, T); 2],
    seed: [T; 2],
    tolerance: T,
    maximum_iterations: usize,
    candidate_only: bool,
) -> Result<Option<IntersectionPoint<T>>, CurveIntersectionError> {
    if seed.into_iter().any(|t| !is_finite(t)) {
        return Err(CurveIntersectionError::NonFiniteEvaluation);
    }
    refine_impl(
        first,
        second,
        ranges,
        Some(seed),
        tolerance,
        maximum_iterations,
        candidate_only,
    )
}
fn refine_impl<T: FloatScalar>(
    first: &dyn Curve<T>,
    second: &dyn Curve<T>,
    ranges: [(T, T); 2],
    seed: Option<[T; 2]>,
    tolerance: T,
    maximum_iterations: usize,
    candidate_only: bool,
) -> Result<Option<IntersectionPoint<T>>, CurveIntersectionError> {
    let half = T::from_f32(0.5);
    let spans = ranges.map(|(low, high)| high - low);
    if spans
        .into_iter()
        .any(|span| !is_finite(span) || span <= T::zero())
    {
        return Err(CurveIntersectionError::NumericalRange);
    }
    // 每条参数独立映射至[0,1]；最小步长不混合两种原生参数单位。
    let native = |i: usize, s: T| ranges[i].0 * (T::one() - s) + ranges[i].1 * s;
    let middle = [native(0, half), native(1, half)];
    let first_scale = length(first.derivative(middle[0])) * spans[0];
    let second_scale = length(second.derivative(middle[1])) * spans[1];
    if !is_finite(first_scale) || !is_finite(second_scale) {
        return Err(CurveIntersectionError::NonFiniteEvaluation);
    }
    let scale = first_scale.max(second_scale).max(tolerance);
    // 为区间覆盖留出余量；发布时仍按调用者原始几何容差复验。
    let normalized_tolerance = (tolerance / scale) * T::from_f32(0.125);
    if !is_finite(normalized_tolerance) || normalized_tolerance <= T::zero() {
        return Err(CurveIntersectionError::NumericalRange);
    }
    let refined = solve_bounded_least_squares_2::<T, 3, _>(
        seed.map_or([half; 2], |seed| {
            [0, 1].map(|i| {
                ((seed[i] - ranges[i].0) / spans[i])
                    .max(T::zero())
                    .min(T::one())
            })
        }),
        [[T::zero(), T::one()]; 2],
        LocalRefinement2Options {
            maximum_iterations,
            residual_tolerance: normalized_tolerance,
            step_tolerance: T::from_f32(1e-10),
            ..LocalRefinement2Options::default()
        },
        |parameters| {
            let t1 = native(0, parameters[0]);
            let t2 = native(1, parameters[1]);
            let residual = (first.evaluate(t1) - second.evaluate(t2)) / scale;
            let a = first.derivative(t1) * (spans[0] / scale);
            let b = second.derivative(t2) * (spans[1] / scale);
            (
                [residual.x, residual.y, residual.z],
                [
                    [a.x, T::zero() - b.x],
                    [a.y, T::zero() - b.y],
                    [a.z, T::zero() - b.z],
                ],
            )
        },
    )
    .map_err(|error| match error {
        LocalRefinementError::InvalidProblem => CurveIntersectionError::InvalidInput,
        LocalRefinementError::NonFiniteEvaluation => CurveIntersectionError::NonFiniteEvaluation,
    })?;
    let t1 = native(0, refined.parameters[0]);
    let t2 = native(1, refined.parameters[1]);
    let a = first.evaluate(t1);
    let b = second.evaluate(t2);
    if !finite_point(a) || !finite_point(b) || !is_finite(refined.residual_norm) {
        return Err(CurveIntersectionError::NonFiniteEvaluation);
    }
    let residual = a - b;
    let distance = length(residual);
    if !is_finite(distance) {
        return Err(CurveIntersectionError::NonFiniteEvaluation);
    }
    // 区间搜索保原1/8收敛余量，避免提前接纳相邻叶中的低精度候选。
    // 仅候选入口允许f32存储限制下满足原世界误差的点，但不带完整覆盖证书。
    if distance > tolerance || (!candidate_only && refined.residual_norm > normalized_tolerance) {
        return Ok(None);
    }
    let first_tangent = first.derivative(t1).try_normalize();
    let second_tangent = second.derivative(t2).try_normalize();
    let point = a * half + b * half;
    if !finite_point(point) {
        return Err(CurveIntersectionError::NonFiniteEvaluation);
    }
    Ok(Some(IntersectionPoint {
        point,
        t1,
        t2: Some(t2),
        intersection_type: if first_tangent
            .zip(second_tangent)
            .is_some_and(|(a, b)| a.dot(b).abs() < T::from_f32(0.99))
        {
            IntersectionType::Transversal
        } else {
            IntersectionType::Tangent
        },
    }))
}

fn finite_point<T: FloatScalar>(point: XYZ<T>) -> bool {
    [point.x, point.y, point.z].into_iter().all(is_finite)
}

fn length<T: FloatScalar>(point: XYZ<T>) -> T {
    rcmg_core::reduction::norm([point.x, point.y, point.z].into_iter())
}
