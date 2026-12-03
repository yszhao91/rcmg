//! 三角实体选定面顶点的拔模变换。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use crate::draft::{DraftDirection, DraftError, DraftParams, DraftType};

/// 仅对指定顶点应用绕拔模轴的锥度变换，未选顶点保持不变。
///
/// `selected_vertices` 应由调用方根据稳定语义面解析得到。中性面模式以
/// `neutral_plane` 的点为轴原点，分型模式以最低选定截面的质心为轴原点。
pub fn draft_selected_vertices(
    vertices: &[XYZ<f32>],
    selected_vertices: &[usize],
    params: &DraftParams,
) -> Result<Vec<XYZ<f32>>, DraftError> {
    if vertices.is_empty() || selected_vertices.is_empty() {
        return Err(DraftError::InvalidGeometry);
    }
    if !params.angle.is_finite() || params.angle.abs() >= 89.0_f32.to_radians() {
        return Err(DraftError::InvalidAngle);
    }
    let DraftDirection::Direction(raw_direction) = params.direction else {
        return Err(DraftError::InvalidGeometry);
    };
    let direction = normalize(raw_direction).ok_or(DraftError::InvalidGeometry)?;
    let mut selected = Vec::new();
    for &index in selected_vertices {
        if index >= vertices.len() { return Err(DraftError::InvalidGeometry); }
        if !selected.contains(&index) { selected.push(index); }
    }
    let (origin, reference_height) = reference_axis(vertices, &selected, direction, params)?;
    let tangent = params.angle.tan();
    let fallback = perpendicular(direction);
    let mut output = vertices.to_vec();
    for index in selected {
        let relative = vertices[index] - origin;
        let axial = dot(relative, direction);
        let height = axial - reference_height;
        let radial = relative - direction * axial;
        let radial_direction = normalize(radial).unwrap_or(fallback);
        output[index] += radial_direction * (height * tangent);
    }
    Ok(output)
}

fn reference_axis(
    vertices: &[XYZ<f32>], selected: &[usize], direction: XYZ<f32>, params: &DraftParams,
) -> Result<(XYZ<f32>, f32), DraftError> {
    if params.draft_type == DraftType::Neutral {
        let Some((point, normal)) = params.neutral_plane else {
            return Err(DraftError::InvalidGeometry);
        };
        if dot(normalize(normal).ok_or(DraftError::InvalidGeometry)?, direction).abs() <= 1.0e-5 {
            return Err(DraftError::InvalidGeometry);
        }
        return Ok((point, 0.0));
    }
    let minimum = selected.iter().map(|index| dot(vertices[*index], direction))
        .min_by(f32::total_cmp).ok_or(DraftError::InvalidGeometry)?;
    let tolerance = 1.0e-5_f32.max(minimum.abs() * 1.0e-6);
    let mut center = XYZ::new(0.0, 0.0, 0.0); let mut count = 0.0;
    for &index in selected {
        let height = dot(vertices[index], direction);
        if (height - minimum).abs() <= tolerance {
            center += vertices[index] - direction * height; count += 1.0;
        }
    }
    if count <= 0.0 { return Err(DraftError::InvalidGeometry); }
    Ok((center * (1.0 / count), minimum))
}

fn normalize(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = dot(value, value).sqrt();
    (length > 1.0e-8).then(|| value * (1.0 / length))
}
fn perpendicular(direction: XYZ<f32>) -> XYZ<f32> {
    let basis = if direction.x.abs() < 0.8 { XYZ::new(1.0, 0.0, 0.0) } else { XYZ::new(0.0, 1.0, 0.0) };
    normalize(cross(direction, basis)).unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}
fn dot(left: XYZ<f32>, right: XYZ<f32>) -> f32 { left.x * right.x + left.y * right.y + left.z * right.z }
fn cross(left: XYZ<f32>, right: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(left.y * right.z - left.z * right.y, left.z * right.x - left.x * right.z, left.x * right.y - left.y * right.x)
}
