//! 工程图断裂带裁剪和二维压缩映射。

use alloc::vec::Vec;
use core::fmt::{Display, Formatter};

use super::{DrawingProjectedEdge, DrawingProjectedView, DrawingViewBounds};

/// 断裂视图生成失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingBreakError {
    /// 保留间隙不是有限非负数。
    InvalidGap,
    /// 几何容差不是有限正数。
    InvalidTolerance,
    /// 断裂线未按两条边界组成断裂带。
    UnpairedBreakLines,
    /// 断裂线端点重合或包含非有限坐标。
    DegenerateBreakLine,
    /// 同一断裂带的两条边界不平行。
    NonParallelBand,
    /// 多个断裂带未使用同一压缩轴。
    NonParallelBands,
    /// 断裂带宽度不大于容差。
    DegenerateBand,
    /// 多个断裂带相互重叠。
    OverlappingBands,
    /// 保留间隙不小于断裂带原始宽度。
    GapExceedsBand,
}

impl Display for DrawingBreakError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::InvalidGap => "断裂视图保留间隙必须是有限非负数",
            Self::InvalidTolerance => "断裂视图容差必须是有限正数",
            Self::UnpairedBreakLines => "断裂线必须按两个平行边界组成一个断裂带",
            Self::DegenerateBreakLine => "断裂线端点重合或包含非有限坐标",
            Self::NonParallelBand => "同一断裂带的两条边界线不平行",
            Self::NonParallelBands => "一个断裂视图中的多个断裂带必须共用同一压缩轴",
            Self::DegenerateBand => "断裂带宽度小于容差",
            Self::OverlappingBands => "多个断裂带在原始图纸坐标中发生交叠",
            Self::GapExceedsBand => "保留间隙必须小于每个断裂带的原始宽度",
        };
        formatter.write_str(message)
    }
}

#[derive(Debug, Clone, Copy)]
struct BreakBand {
    normal: [f32; 2],
    lower: f32,
    upper: f32,
}

/// 删除成对断裂线之间的图纸区间，并把远侧几何压缩到指定间隙。
pub fn compress_broken_view(
    view: &DrawingProjectedView,
    break_lines: &[[[f32; 2]; 2]],
    retained_gap: f32,
    tolerance: f32,
) -> Result<DrawingProjectedView, DrawingBreakError> {
    if !retained_gap.is_finite() || retained_gap < 0.0 {
        return Err(DrawingBreakError::InvalidGap);
    }
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(DrawingBreakError::InvalidTolerance);
    }
    if break_lines.is_empty() || !break_lines.len().is_multiple_of(2) {
        return Err(DrawingBreakError::UnpairedBreakLines);
    }
    let mut bands = break_lines
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| band(pair[0], pair[1], tolerance))
        .collect::<Result<Vec<_>, _>>()?;
    let reference_normal = bands[0].normal;
    for band in &mut bands {
        if cross(reference_normal, band.normal).abs() > 1.0e-4 {
            return Err(DrawingBreakError::NonParallelBands);
        }
        if dot(reference_normal, band.normal) < 0.0 {
            band.normal = [-band.normal[0], -band.normal[1]];
            (band.lower, band.upper) = (-band.upper, -band.lower);
        }
        band.normal = reference_normal;
    }
    bands.sort_by(|first, second| first.lower.total_cmp(&second.lower));
    for pair in bands.windows(2) {
        if pair[1].lower < pair[0].upper - tolerance {
            return Err(DrawingBreakError::OverlappingBands);
        }
    }
    let mut result = view.clone();
    let mut cumulative_compression = 0.0;
    for original in bands {
        let width = original.upper - original.lower;
        if retained_gap >= width - tolerance {
            return Err(DrawingBreakError::GapExceedsBand);
        }
        let adjusted = BreakBand {
            normal: reference_normal,
            lower: original.lower - cumulative_compression,
            upper: original.upper - cumulative_compression,
        };
        result.edges = compress_edges(&result.edges, adjusted, retained_gap, tolerance);
        result.bounds = bounds(&result.edges);
        cumulative_compression += width - retained_gap;
    }
    Ok(result)
}

fn band(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    tolerance: f32,
) -> Result<BreakBand, DrawingBreakError> {
    let first_direction = direction(first)?;
    let second_direction = direction(second)?;
    if cross(first_direction, second_direction).abs() > 1.0e-4 {
        return Err(DrawingBreakError::NonParallelBand);
    }
    let normal = [-first_direction[1], first_direction[0]];
    let first_offset = dot(normal, first[0]);
    let second_offset = dot(normal, second[0]);
    let lower = first_offset.min(second_offset);
    let upper = first_offset.max(second_offset);
    if upper - lower <= tolerance {
        return Err(DrawingBreakError::DegenerateBand);
    }
    Ok(BreakBand {
        normal,
        lower,
        upper,
    })
}

fn compress_edges(
    edges: &[DrawingProjectedEdge],
    band: BreakBand,
    gap: f32,
    tolerance: f32,
) -> Vec<DrawingProjectedEdge> {
    let mut output = Vec::new();
    for edge in edges {
        for segment in edge.points.windows(2) {
            for points in compress_segment(segment[0], segment[1], band, gap, tolerance) {
                output.push(DrawingProjectedEdge {
                    source: edge.source.clone(),
                    kind: edge.kind,
                    visibility: edge.visibility,
                    points: points.into(),
                });
            }
        }
    }
    merge_adjacent(output, tolerance)
}

fn compress_segment(
    start: [f32; 2],
    end: [f32; 2],
    band: BreakBand,
    gap: f32,
    tolerance: f32,
) -> Vec<[[f32; 2]; 2]> {
    let start_coordinate = dot(band.normal, start);
    let end_coordinate = dot(band.normal, end);
    let mut parameters = alloc::vec![0.0, 1.0];
    let delta = end_coordinate - start_coordinate;
    if delta.abs() > tolerance {
        for boundary in [band.lower, band.upper] {
            let parameter = (boundary - start_coordinate) / delta;
            if parameter > tolerance && parameter < 1.0 - tolerance {
                parameters.push(parameter);
            }
        }
    }
    parameters.sort_by(f32::total_cmp);
    let removed_width = (band.upper - band.lower - gap).max(0.0);
    let mut output = Vec::new();
    for interval in parameters.windows(2) {
        let middle = (interval[0] + interval[1]) * 0.5;
        let middle_coordinate = start_coordinate + delta * middle;
        if middle_coordinate > band.lower + tolerance && middle_coordinate < band.upper - tolerance
        {
            continue;
        }
        let mut first = interpolate(start, end, interval[0]);
        let mut second = interpolate(start, end, interval[1]);
        if middle_coordinate >= band.upper - tolerance {
            let shift = [
                band.normal[0] * removed_width,
                band.normal[1] * removed_width,
            ];
            first = [first[0] - shift[0], first[1] - shift[1]];
            second = [second[0] - shift[0], second[1] - shift[1]];
        }
        if squared_distance(first, second) > tolerance * tolerance {
            output.push([first, second]);
        }
    }
    output
}

fn merge_adjacent(edges: Vec<DrawingProjectedEdge>, tolerance: f32) -> Vec<DrawingProjectedEdge> {
    let mut merged: Vec<DrawingProjectedEdge> = Vec::new();
    for edge in edges {
        if let Some(previous) = merged.last_mut()
            && previous.source == edge.source
            && previous.kind == edge.kind
            && previous.visibility == edge.visibility
            && squared_distance(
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

fn direction(line: [[f32; 2]; 2]) -> Result<[f32; 2], DrawingBreakError> {
    if line
        .iter()
        .flatten()
        .any(|coordinate| !coordinate.is_finite())
    {
        return Err(DrawingBreakError::DegenerateBreakLine);
    }
    let value = [line[1][0] - line[0][0], line[1][1] - line[0][1]];
    let length = dot(value, value).sqrt();
    if length <= 1.0e-12 {
        return Err(DrawingBreakError::DegenerateBreakLine);
    }
    Ok([value[0] / length, value[1] / length])
}

fn interpolate(start: [f32; 2], end: [f32; 2], parameter: f32) -> [f32; 2] {
    [
        start[0] + (end[0] - start[0]) * parameter,
        start[1] + (end[1] - start[1]) * parameter,
    ]
}

fn dot(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[0] + first[1] * second[1]
}

fn cross(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[1] - first[1] * second[0]
}

fn squared_distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    let x = first[0] - second[0];
    let y = first[1] - second[1];
    x * x + y * y
}
