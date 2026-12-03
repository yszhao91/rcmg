//! 任意轴旋转生成网格。

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_mesh::triangulate_simple_polygon_3d;

use super::{ExtrudeResult, Profile};

const REVOLVE_TOLERANCE: f32 = 1.0e-6;

/// 任意轴旋转参数。
#[derive(Debug, Clone)]
pub struct RevolveParams {
    /// 有序轮廓。
    pub profile: Profile,
    /// 轴原点。
    pub axis_origin: XYZ<f32>,
    /// 轴方向。
    pub axis_direction: XYZ<f32>,
    /// 旋转角度，单位为弧度。
    pub angle: f32,
    /// 环向离散段数。
    pub segments: usize,
    /// 是否将轮廓视为闭合区域并在部分旋转时生成端盖。
    pub close_profile: bool,
}

/// 旋转失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevolveError {
    /// 角度或分段无效。
    InvalidParameter,
    /// 旋转轴退化。
    InvalidAxis,
    /// 轮廓不足、非有限或无法三角化。
    InvalidProfile,
}

impl core::fmt::Display for RevolveError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidParameter => write!(formatter, "旋转角度或离散段数无效"),
            Self::InvalidAxis => write!(formatter, "旋转轴方向退化"),
            Self::InvalidProfile => write!(formatter, "旋转轮廓无效"),
        }
    }
}

/// 绕任意轴旋转轮廓。
pub fn try_revolve(params: RevolveParams) -> Result<ExtrudeResult, RevolveError> {
    if !params.angle.is_finite() || params.angle.abs() <= REVOLVE_TOLERANCE || params.segments == 0 {
        return Err(RevolveError::InvalidParameter);
    }
    let profile_count = params.profile.points.len();
    let minimum = if params.close_profile { 3 } else { 2 };
    if profile_count < minimum || params.profile.points.iter().any(|point| !finite(*point)) {
        return Err(RevolveError::InvalidProfile);
    }
    let axis_length = params.axis_direction.length();
    if !axis_length.is_finite() || axis_length <= REVOLVE_TOLERANCE { return Err(RevolveError::InvalidAxis); }
    let axis = params.axis_direction / axis_length;
    let mut vertices = Vec::with_capacity(profile_count * (params.segments + 1));
    for segment in 0..=params.segments {
        let angle = params.angle * segment as f32 / params.segments as f32;
        for point in &params.profile.points {
            vertices.push(params.axis_origin + rotate(*point - params.axis_origin, axis, angle));
        }
    }
    let edge_count = if params.close_profile { profile_count } else { profile_count - 1 };
    let mut indices = Vec::with_capacity(params.segments * edge_count * 6);
    for segment in 0..params.segments {
        for profile in 0..edge_count {
            let next = (profile + 1) % profile_count;
            let first = segment * profile_count + profile;
            let second = segment * profile_count + next;
            let third = (segment + 1) * profile_count + profile;
            let fourth = (segment + 1) * profile_count + next;
            indices.extend([first, third, second, second, third, fourth]);
        }
    }
    if params.close_profile && params.angle.abs() < core::f32::consts::TAU - REVOLVE_TOLERANCE {
        let cap = triangulate_simple_polygon_3d(&params.profile.points, REVOLVE_TOLERANCE as f64)
            .map_err(|_| RevolveError::InvalidProfile)?;
        for triangle in &cap { indices.extend([triangle[0], triangle[2], triangle[1]]); }
        let end = params.segments * profile_count;
        for triangle in cap { indices.extend(triangle.map(|index| end + index)); }
    }
    Ok(ExtrudeResult { vertices, indices })
}

/// 兼容旧调用的全局 Y 轴闭合轮廓旋转。无效输入返回空网格。
pub fn revolve(profile: &Profile, angle: f32, segments: usize) -> ExtrudeResult {
    try_revolve(RevolveParams {
        profile: profile.clone(),
        axis_origin: XYZ::new(0.0, 0.0, 0.0),
        axis_direction: XYZ::new(0.0, 1.0, 0.0),
        angle,
        segments,
        close_profile: true,
    }).unwrap_or_else(|_| ExtrudeResult { vertices: Vec::new(), indices: Vec::new() })
}

fn rotate(vector: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let (sine, cosine) = angle.sin_cos();
    vector * cosine + axis.cross(vector) * sine + axis * axis.dot(vector) * (1.0 - cosine)
}

fn finite(point: XYZ<f32>) -> bool { point.x.is_finite() && point.y.is_finite() && point.z.is_finite() }
