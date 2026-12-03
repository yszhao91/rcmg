//! 统一三角化端盖的直线拉伸。

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_mesh::{PolygonTriangulationError, triangulate_simple_polygon_3d};

use super::Profile;

const EXTRUDE_TOLERANCE: f64 = 1.0e-8;

/// 拉伸三角网格。
#[derive(Debug, Clone, PartialEq)]
pub struct ExtrudeResult {
    /// 焊接顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 三角形索引。
    pub indices: Vec<usize>,
}

impl ExtrudeResult {
    fn empty() -> Self { Self { vertices: Vec::new(), indices: Vec::new() } }
}

/// 拉伸失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtrudeError {
    /// 距离为零或不是有限值。
    InvalidDistance,
    /// 轮廓不足三个点或三角化失败。
    InvalidProfile,
}

impl core::fmt::Display for ExtrudeError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidDistance => write!(formatter, "拉伸距离必须是非零有限值"),
            Self::InvalidProfile => write!(formatter, "拉伸轮廓退化、自交、非共面或无效"),
        }
    }
}

/// 沿全局 Z 轴拉伸闭合轮廓并生成凹多边形安全端盖。
pub fn try_extrude(profile: &Profile, distance: f32) -> Result<ExtrudeResult, ExtrudeError> {
    if !distance.is_finite() || distance.abs() <= EXTRUDE_TOLERANCE as f32 {
        return Err(ExtrudeError::InvalidDistance);
    }
    let cap = triangulate_simple_polygon_3d(&profile.points, EXTRUDE_TOLERANCE)
        .map_err(map_triangulation_error)?;
    let count = profile.points.len();
    let mut vertices = Vec::with_capacity(count * 2);
    vertices.extend(profile.points.iter().copied());
    vertices.extend(profile.points.iter().map(|point| *point + XYZ::new(0.0, 0.0, distance)));
    let mut indices = Vec::with_capacity(count * 6 + cap.len() * 6);
    for index in 0..count {
        let next = (index + 1) % count;
        let triangles = [[index, next, index + count], [next, next + count, index + count]];
        for triangle in triangles {
            if distance > 0.0 { indices.extend(triangle); } else { indices.extend([triangle[0], triangle[2], triangle[1]]); }
        }
    }
    for triangle in &cap {
        if distance > 0.0 { indices.extend([triangle[0], triangle[2], triangle[1]]); }
        else { indices.extend(*triangle); }
    }
    for triangle in cap {
        let triangle = triangle.map(|index| index + count);
        if distance > 0.0 { indices.extend(triangle); }
        else { indices.extend([triangle[0], triangle[2], triangle[1]]); }
    }
    Ok(ExtrudeResult { vertices, indices })
}

/// 兼容旧调用的拉伸入口。无效输入返回空网格，新代码应使用 [`try_extrude`]。
pub fn extrude(profile: &Profile, distance: f32) -> ExtrudeResult {
    try_extrude(profile, distance).unwrap_or_else(|_| ExtrudeResult::empty())
}

fn map_triangulation_error(_: PolygonTriangulationError) -> ExtrudeError { ExtrudeError::InvalidProfile }
