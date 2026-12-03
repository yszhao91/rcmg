//! 离散参数环的距离、相交和面积基础算法。

pub(super) fn point_segment_distance_squared(
    point: [f32; 2],
    start: [f32; 2],
    end: [f32; 2],
) -> f32 {
    let edge = [end[0] - start[0], end[1] - start[1]];
    let edge_length_squared = length_squared(edge);
    if edge_length_squared <= 0.0 {
        return distance_squared(point, start);
    }
    let parameter = (((point[0] - start[0]) * edge[0] + (point[1] - start[1]) * edge[1])
        / edge_length_squared)
        .clamp(0.0, 1.0);
    distance_squared(
        point,
        [
            start[0] + edge[0] * parameter,
            start[1] + edge[1] * parameter,
        ],
    )
}

pub(super) fn point_segment_distance(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    point_segment_distance_squared(point, start, end).sqrt()
}

pub(super) fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    distance_squared(first, second).sqrt()
}

fn distance_squared(first: [f32; 2], second: [f32; 2]) -> f32 {
    let delta_u = first[0] - second[0];
    let delta_v = first[1] - second[1];
    delta_u * delta_u + delta_v * delta_v
}

pub(super) fn segment_intersection_parameter(
    start: [f32; 2],
    end: [f32; 2],
    first: [f32; 2],
    second: [f32; 2],
    tolerance: f32,
) -> Option<f32> {
    let direction = [end[0] - start[0], end[1] - start[1]];
    let boundary = [second[0] - first[0], second[1] - first[1]];
    let denominator = cross2(direction, boundary);
    let direction_length_squared = length_squared(direction);
    let boundary_length_squared = length_squared(boundary);
    if direction_length_squared <= f32::MIN_POSITIVE
        || boundary_length_squared <= f32::MIN_POSITIVE
        || denominator * denominator
            <= f32::EPSILON * f32::EPSILON * direction_length_squared * boundary_length_squared
    {
        return None;
    }
    let offset = [first[0] - start[0], first[1] - start[1]];
    let parameter = cross2(offset, boundary) / denominator;
    let boundary_parameter = cross2(offset, direction) / denominator;
    if parameter >= -tolerance
        && parameter <= 1.0 + tolerance
        && boundary_parameter >= -tolerance
        && boundary_parameter <= 1.0 + tolerance
    {
        Some(parameter.clamp(0.0, 1.0))
    } else {
        None
    }
}

fn cross2(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[1] - first[1] * second[0]
}

fn length_squared(value: [f32; 2]) -> f32 {
    value[0] * value[0] + value[1] * value[1]
}

/// 旧f32返回面向已有诊断/几何估计；判号/跨尺度比较应使用展开式。
pub(super) fn signed_area(boundary: &[[f32; 2]]) -> f32 {
    signed_area_expansion(boundary).map_or(f32::NAN, |area| area.estimate() as f32)
}

/// 有限f32顶点多边形的精确有向面积；只复用既有Expansion64算术。
/// f32乘积最多48位有效数且指数[-298,256]，f64乘积与二分均精确、无溢出/下溢。
/// 逐边精确差及展开式加和避免大平移消去；不引入面积epsilon或移动原坐标。
pub(super) fn signed_area_expansion(
    boundary: &[[f32; 2]],
) -> Result<rcmg_scalar::Expansion64, super::PCurveDomainError> {
    if boundary.iter().flatten().any(|v| !v.is_finite()) {
        return Err(super::PCurveDomainError::InvalidTopology);
    }
    let mut area = rcmg_scalar::Expansion64::scalar(0.);
    for i in 0..boundary.len() {
        let a = boundary[i];
        let b = boundary[(i + 1) % boundary.len()];
        let left = f64::from(a[0]) * f64::from(b[1]) * 0.5;
        let right = f64::from(b[0]) * f64::from(a[1]) * 0.5;
        area = area.add(&rcmg_scalar::Expansion64::difference(left, right));
    }
    Ok(area)
}

#[cfg(test)]
#[path = "loop_geometry_area_tests.rs"]
mod area_tests;

pub(super) fn parameter_extent(boundary: &[[f32; 2]]) -> f32 {
    let min_u = boundary
        .iter()
        .map(|point| point[0])
        .fold(f32::INFINITY, f32::min);
    let max_u = boundary
        .iter()
        .map(|point| point[0])
        .fold(f32::NEG_INFINITY, f32::max);
    let min_v = boundary
        .iter()
        .map(|point| point[1])
        .fold(f32::INFINITY, f32::min);
    let max_v = boundary
        .iter()
        .map(|point| point[1])
        .fold(f32::NEG_INFINITY, f32::max);
    (max_u - min_u).max(max_v - min_v)
}
