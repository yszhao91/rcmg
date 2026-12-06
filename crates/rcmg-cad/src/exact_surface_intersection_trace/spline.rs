//! 原采样点列到交线样条的装配，不另建曲线模型。
use super::geometry::{aligned, tangent};
use super::{ExactSurfaceIntersectionTraceError, ExactSurfaceIntersectionTraceOptions};
use crate::{ExactAnalyticSurface, ExactIntersectionSpline3};
use alloc::vec::Vec;
use rcmg_core::XYZ;

pub(super) fn spline(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    points: Vec<XYZ<f32>>,
    closed: bool,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<ExactIntersectionSpline3, ExactSurfaceIntersectionTraceError> {
    if points.len() < 2 {
        return Err(ExactSurfaceIntersectionTraceError::InvalidInput);
    }
    let mut tangents = Vec::with_capacity(points.len());
    for index in 0..points.len() {
        let chord = if index + 1 < points.len() {
            points[index + 1] - points[index]
        } else {
            points[index] - points[index - 1]
        };
        tangents.push(aligned(
            tangent(first, second, points[index], options)?,
            chord,
        ));
    }
    let segments = points
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            let length = (pair[1] - pair[0]).length() / 3.0;
            [
                pair[0],
                pair[0] + tangents[index] * length,
                pair[1] - tangents[index + 1] * length,
                pair[1],
            ]
        })
        .collect();
    ExactIntersectionSpline3::new(segments, closed, options.geometric_tolerance)
        .map_err(ExactSurfaceIntersectionTraceError::Spline)
}
