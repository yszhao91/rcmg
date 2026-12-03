//! 扫掠网格构造。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::{PolylineFrame, rotation_minimizing_frames};
use rcmg_mesh::triangulate_simple_polygon_3d;

use super::{SweepError, SweepParams, SweepResult};

/// 沿路径的旋转最小化标架放置轮廓并生成封闭三角实体。
pub fn sweep<T: FloatScalar>(params: SweepParams<T>) -> Result<SweepResult<T>, SweepError> {
    validate(&params)?;
    let profile_count = params.profile.points.len();
    let path_count = params.path_points.len();
    let frames = rotation_minimizing_frames(&params.path_points, T::from_f32(1.0e-6))
        .map_err(|_| SweepError::InvalidPathFrame)?;
    let cap = triangulate_simple_polygon_3d(&params.profile.points, 1.0e-8)
        .map_err(|_| SweepError::InvalidParameter)?;
    let mut vertices = Vec::with_capacity(profile_count * path_count);
    for (index, frame) in frames.iter().enumerate() {
        let parameter = T::from_f32(index as f32) / T::from_f32((path_count - 1) as f32);
        let scale = params.scale_start + (params.scale_end - params.scale_start) * parameter;
        let twist = params.twist.unwrap_or(T::ZERO) * parameter;
        for point in &params.profile.points {
            vertices.push(transform(*point, *frame, scale, twist));
        }
    }

    let mut indices =
        Vec::with_capacity((path_count - 1) * profile_count * 6 + (profile_count - 2) * 6);
    for path in 0..path_count - 1 {
        for profile in 0..profile_count {
            let next = (profile + 1) % profile_count;
            let first = path * profile_count + profile;
            let second = path * profile_count + next;
            let third = (path + 1) * profile_count + profile;
            let fourth = (path + 1) * profile_count + next;
            indices.extend([first, second, third, second, fourth, third]);
        }
    }
    for triangle in &cap {
        indices.extend([triangle[0], triangle[2], triangle[1]]);
    }
    let end = (path_count - 1) * profile_count;
    for triangle in cap {
        indices.extend(triangle.map(|index| end + index));
    }
    Ok(SweepResult { vertices, indices })
}

fn validate<T: FloatScalar>(params: &SweepParams<T>) -> Result<(), SweepError> {
    if params.path_points.len() < 2 {
        return Err(SweepError::InsufficientPathPoints);
    }
    if params.profile.points.len() < 3 {
        return Err(SweepError::InsufficientProfilePoints);
    }
    if !finite(params.scale_start)
        || !finite(params.scale_end)
        || params.scale_start <= T::ZERO
        || params.scale_end <= T::ZERO
        || params.twist.is_some_and(|twist| !finite(twist))
        || params
            .profile
            .points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite())
    {
        return Err(SweepError::InvalidParameter);
    }
    Ok(())
}

fn transform<T: FloatScalar>(
    point: XYZ<f32>,
    frame: PolylineFrame<T>,
    scale: T,
    twist: T,
) -> XYZ<T> {
    let (sine, cosine) = twist.sin_cos();
    let x = T::from_f32(point.x) * scale;
    let y = T::from_f32(point.y) * scale;
    let z = T::from_f32(point.z) * scale;
    let twisted_x = x * cosine - y * sine;
    let twisted_y = x * sine + y * cosine;
    frame.origin + frame.normal * twisted_x + frame.binormal * twisted_y + frame.tangent * z
}

fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}
