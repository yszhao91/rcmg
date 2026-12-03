//! 局部剖视的二维边界裁剪与视图合成。

use alloc::vec::Vec;
use core::fmt::{Display, Formatter};

use super::{
    DrawingLineKind, DrawingLineSource, DrawingLineVisibility, DrawingProjectedEdge,
    DrawingProjectedView, DrawingViewBounds,
};

/// 局部剖视合成失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingBreakoutError {
    /// 几何容差不是有限正数。
    InvalidTolerance,
    /// 局部剖切边界退化或包含非有限坐标。
    InvalidBoundary,
    /// 局部剖切边界发生自交。
    SelfIntersectingBoundary,
}

impl Display for DrawingBreakoutError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "局部剖视二维容差必须是有限正数",
            Self::InvalidBoundary => "局部剖视边界必须是有限、非退化的闭合多边形",
            Self::SelfIntersectingBoundary => "局部剖视边界不允许自相交",
        };
        formatter.write_str(message)
    }
}

/// 把基础视图的边界外部与深度剖视的边界内部合成为局部剖视。
pub fn compose_breakout_view(
    base: &DrawingProjectedView,
    section: &DrawingProjectedView,
    boundary: &[[f32; 2]],
    tolerance: f32,
) -> Result<DrawingProjectedView, DrawingBreakoutError> {
    validate(boundary, tolerance)?;
    let mut edges = clip_edges(&base.edges, boundary, false, tolerance);
    edges.extend(clip_edges(&section.edges, boundary, true, tolerance));
    let mut closed = boundary.to_vec();
    closed.push(boundary[0]);
    edges.push(DrawingProjectedEdge {
        source: DrawingLineSource::Generated,
        kind: DrawingLineKind::BreakBoundary,
        visibility: DrawingLineVisibility::Visible,
        points: closed,
    });
    Ok(DrawingProjectedView {
        bounds: bounds(&edges),
        edges,
    })
}

fn validate(boundary: &[[f32; 2]], tolerance: f32) -> Result<(), DrawingBreakoutError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(DrawingBreakoutError::InvalidTolerance);
    }
    if boundary.len() < 3
        || boundary.iter().flatten().any(|value| !value.is_finite())
        || signed_area(boundary).abs() <= tolerance * tolerance
    {
        return Err(DrawingBreakoutError::InvalidBoundary);
    }
    for first in 0..boundary.len() {
        let first_next = (first + 1) % boundary.len();
        for second in first + 1..boundary.len() {
            let second_next = (second + 1) % boundary.len();
            if first == second || first_next == second || second_next == first {
                continue;
            }
            if segment_intersection(
                boundary[first],
                boundary[first_next],
                boundary[second],
                boundary[second_next],
                tolerance,
            )
            .is_some()
            {
                return Err(DrawingBreakoutError::SelfIntersectingBoundary);
            }
        }
    }
    Ok(())
}

fn clip_edges(
    edges: &[DrawingProjectedEdge],
    boundary: &[[f32; 2]],
    keep_inside: bool,
    tolerance: f32,
) -> Vec<DrawingProjectedEdge> {
    let mut result = Vec::new();
    for edge in edges {
        for segment in edge.points.windows(2) {
            let mut parameters = alloc::vec![0.0, 1.0];
            for index in 0..boundary.len() {
                let next = (index + 1) % boundary.len();
                if let Some(parameter) = segment_intersection_parameter(
                    segment[0],
                    segment[1],
                    boundary[index],
                    boundary[next],
                    tolerance,
                ) && parameter > tolerance
                    && parameter < 1.0 - tolerance
                {
                    parameters.push(parameter);
                }
            }
            parameters.sort_by(f32::total_cmp);
            parameters.dedup_by(|first, second| (*first - *second).abs() <= tolerance);
            for interval in parameters.windows(2) {
                let middle = interpolate(segment[0], segment[1], (interval[0] + interval[1]) * 0.5);
                if point_inside(middle, boundary) == keep_inside {
                    result.push(DrawingProjectedEdge {
                        source: edge.source.clone(),
                        kind: edge.kind,
                        visibility: edge.visibility,
                        points: alloc::vec![
                            interpolate(segment[0], segment[1], interval[0]),
                            interpolate(segment[0], segment[1], interval[1]),
                        ],
                    });
                }
            }
        }
    }
    merge_adjacent(result, tolerance)
}

fn point_inside(point: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    for index in 0..polygon.len() {
        let first = polygon[index];
        let second = polygon[(index + 1) % polygon.len()];
        if (first[1] > point[1]) != (second[1] > point[1]) {
            let abscissa =
                first[0] + (point[1] - first[1]) * (second[0] - first[0]) / (second[1] - first[1]);
            if point[0] < abscissa {
                inside = !inside;
            }
        }
    }
    inside
}

fn segment_intersection(
    first_start: [f32; 2],
    first_end: [f32; 2],
    second_start: [f32; 2],
    second_end: [f32; 2],
    tolerance: f32,
) -> Option<[f32; 2]> {
    let parameter = segment_intersection_parameter(
        first_start,
        first_end,
        second_start,
        second_end,
        tolerance,
    )?;
    Some(interpolate(first_start, first_end, parameter))
}

fn segment_intersection_parameter(
    start: [f32; 2],
    end: [f32; 2],
    boundary_start: [f32; 2],
    boundary_end: [f32; 2],
    tolerance: f32,
) -> Option<f32> {
    let direction = subtract(end, start);
    let boundary_direction = subtract(boundary_end, boundary_start);
    let denominator = cross(direction, boundary_direction);
    if denominator.abs() <= tolerance {
        return None;
    }
    let offset = subtract(boundary_start, start);
    let first = cross(offset, boundary_direction) / denominator;
    let second = cross(offset, direction) / denominator;
    (first >= -tolerance
        && first <= 1.0 + tolerance
        && second >= -tolerance
        && second <= 1.0 + tolerance)
        .then_some(first.clamp(0.0, 1.0))
}

fn merge_adjacent(edges: Vec<DrawingProjectedEdge>, tolerance: f32) -> Vec<DrawingProjectedEdge> {
    let mut merged: Vec<DrawingProjectedEdge> = Vec::new();
    for edge in edges {
        if let Some(previous) = merged.last_mut()
            && previous.source == edge.source
            && previous.kind == edge.kind
            && previous.visibility == edge.visibility
            && distance_squared(
                *previous.points.last().unwrap_or(&[f32::NAN; 2]),
                edge.points[0],
            ) <= tolerance * tolerance
        {
            previous.points.extend(edge.points.into_iter().skip(1));
        } else {
            merged.push(edge);
        }
    }
    merged
}

fn bounds(edges: &[DrawingProjectedEdge]) -> Option<DrawingViewBounds> {
    let first = *edges.first()?.points.first()?;
    let mut minimum = first;
    let mut maximum = first;
    for point in edges.iter().flat_map(|edge| &edge.points) {
        minimum[0] = minimum[0].min(point[0]);
        minimum[1] = minimum[1].min(point[1]);
        maximum[0] = maximum[0].max(point[0]);
        maximum[1] = maximum[1].max(point[1]);
    }
    Some(DrawingViewBounds { minimum, maximum })
}

fn signed_area(points: &[[f32; 2]]) -> f32 {
    (0..points.len())
        .map(|index| {
            let next = (index + 1) % points.len();
            points[index][0] * points[next][1] - points[next][0] * points[index][1]
        })
        .sum::<f32>()
        * 0.5
}

fn interpolate(start: [f32; 2], end: [f32; 2], parameter: f32) -> [f32; 2] {
    [
        start[0] + (end[0] - start[0]) * parameter,
        start[1] + (end[1] - start[1]) * parameter,
    ]
}

fn subtract(first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
    [first[0] - second[0], first[1] - second[1]]
}

fn cross(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[1] - first[1] * second[0]
}

fn distance_squared(first: [f32; 2], second: [f32; 2]) -> f32 {
    let delta = subtract(first, second);
    delta[0] * delta[0] + delta[1] * delta[1]
}
