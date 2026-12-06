//! 原步进与闭环状态；域/隐式计算复用同一校正器。
use super::geometry::{aligned, correct, inside, segment_error, tangent};
use super::{ExactSurfaceIntersectionTraceError, ExactSurfaceIntersectionTraceOptions};
use crate::ExactAnalyticSurface;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::TessellatedParameterFace;

#[cfg(test)]
#[path = "march/tests.rs"]
mod tests;

pub(super) struct MarchResult {
    pub(super) points: Vec<XYZ<f32>>,
    pub(super) closed: bool,
}

pub(super) fn march(
    first: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    seed: XYZ<f32>,
    initial: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<MarchResult, ExactSurfaceIntersectionTraceError> {
    let mut points = alloc::vec![seed];
    let mut direction = initial;
    let mut step = options.maximum_step;
    let mut departed_seed = false;
    for _ in 0..options.maximum_steps {
        let current = *points
            .last()
            .ok_or(ExactSurfaceIntersectionTraceError::InvalidInput)?;
        let mut accepted = None;
        while step >= options.minimum_step {
            let predictor = current + direction * step;
            let candidate = match correct(first, second, predictor, direction, options, true) {
                Ok(candidate) => candidate,
                Err(ExactSurfaceIntersectionTraceError::CorrectionNotConverged) => {
                    step *= 0.5;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let next_tangent = aligned(tangent(first, second, candidate, options)?, direction);
            if segment_error(
                first,
                second,
                current,
                candidate,
                direction,
                next_tangent,
                options,
            )? <= options.geometric_tolerance
            {
                accepted = Some((candidate, next_tangent));
                break;
            }
            step *= 0.5;
        }
        let (candidate, next_tangent) =
            accepted.ok_or(ExactSurfaceIntersectionTraceError::StepSizeExhausted)?;
        if candidate == current {
            return Err(ExactSurfaceIntersectionTraceError::StepSizeExhausted);
        }
        departed_seed |= (candidate - seed).length() > options.closure_tolerance;
        points.push(candidate);
        if departed_seed
            && closes_loop(
                first,
                second,
                seed,
                initial,
                [current, candidate],
                [direction, next_tangent],
                options,
            )?
        {
            *points
                .last_mut()
                .ok_or(ExactSurfaceIntersectionTraceError::InvalidInput)? = seed;
            return Ok(MarchResult {
                points,
                closed: true,
            });
        }
        if !inside(first, first_domain, candidate, options)?
            || !inside(second, second_domain, candidate, options)?
        {
            return Ok(MarchResult {
                points,
                closed: false,
            });
        }
        direction = next_tangent;
        step = (step * 1.5).min(options.maximum_step);
    }
    Err(ExactSurfaceIntersectionTraceError::TraversalLimit)
}

/// 闭环必须已经离开起点邻域并同向返回；步长跨过起点时，复用原双面校正器
/// 精化初始切向法平面上的交点，再验证接回种子的实际弧段误差。
fn closes_loop(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    seed: XYZ<f32>,
    initial: XYZ<f32>,
    segment: [XYZ<f32>; 2],
    directions: [XYZ<f32>; 2],
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<bool, ExactSurfaceIntersectionTraceError> {
    let [start, end] = segment;
    let [start_tangent, end_tangent] = directions;
    if end_tangent.dot(initial) <= 0.0 {
        return Ok(false);
    }
    if (end - seed).length() > options.closure_tolerance {
        let before = (start - seed).dot(initial);
        let after = (end - seed).dot(initial);
        if before >= 0.0 || after < 0.0 {
            return Ok(false);
        }
        let parameter = -before / (after - before);
        let predictor = start + (end - start) * parameter;
        let crossing = correct(first, second, predictor, initial, options, true)?;
        if (crossing - seed).length() > options.closure_tolerance {
            return Ok(false);
        }
    }
    Ok(
        segment_error(first, second, start, seed, start_tangent, initial, options)?
            <= options.geometric_tolerance,
    )
}
