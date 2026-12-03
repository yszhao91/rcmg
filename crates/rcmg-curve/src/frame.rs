//! 离散空间曲线的旋转最小化标架。

use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};

use crate::scalar::is_finite;

/// 折线路径标架错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolylineFrameError {
    /// 路径不足两个采样点。
    InsufficientPoints,
    /// 容差、坐标或中间结果不是有限值。
    NonFiniteInput,
    /// 路径包含重复或数值退化线段。
    DegenerateSegment,
    /// 相邻路径段发生精确反向，无法唯一传递标架。
    TangentReversal,
}

impl core::fmt::Display for PolylineFrameError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InsufficientPoints => write!(formatter, "折线路径至少需要两个点"),
            Self::NonFiniteInput => write!(formatter, "路径或标架容差包含非有限值"),
            Self::DegenerateSegment => write!(formatter, "路径包含退化线段"),
            Self::TangentReversal => write!(formatter, "路径存在无法唯一传递标架的切向反转"),
        }
    }
}

impl core::error::Error for PolylineFrameError {}

/// 路径采样点处的右手旋转最小化标架。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolylineFrame<T: FloatScalar> {
    /// 标架原点。
    pub origin: XYZ<T>,
    /// 单位切向量。
    pub tangent: XYZ<T>,
    /// 单位法向量。
    pub normal: XYZ<T>,
    /// 单位副法向量。
    pub binormal: XYZ<T>,
}

/// 为离散空间路径建立 Bishop 风格旋转最小化标架。
pub fn rotation_minimizing_frames<T: FloatScalar>(
    points: &[XYZ<T>],
    tolerance: T,
) -> Result<Vec<PolylineFrame<T>>, PolylineFrameError> {
    if points.len() < 2 {
        return Err(PolylineFrameError::InsufficientPoints);
    }
    if !is_finite(tolerance)
        || tolerance <= T::ZERO
        || points.iter().any(|point| !is_finite_point(*point))
    {
        return Err(PolylineFrameError::NonFiniteInput);
    }

    let segments = points
        .windows(2)
        .map(|pair| unit(pair[1] - pair[0], tolerance))
        .collect::<Result<Vec<_>, _>>()?;
    let mut tangents = vec![segments[0]; points.len()];
    tangents[points.len() - 1] = segments[segments.len() - 1];
    for index in 1..points.len() - 1 {
        tangents[index] = unit(segments[index - 1] + segments[index], tolerance)
            .map_err(|_| PolylineFrameError::TangentReversal)?;
    }

    let mut frames = Vec::with_capacity(points.len());
    let reference = if tangents[0].z.abs() < T::from_f32(0.9) {
        XYZ::new(T::ZERO, T::ZERO, T::ONE)
    } else {
        XYZ::new(T::ONE, T::ZERO, T::ZERO)
    };
    let first_normal = unit(reference.cross(tangents[0]), tolerance)?;
    frames.push(frame(points[0], tangents[0], first_normal, tolerance)?);

    for index in 1..points.len() {
        let previous = frames[index - 1];
        let tangent = tangents[index];
        let axis = previous.tangent.cross(tangent);
        let axis_length = axis.length();
        let alignment = previous
            .tangent
            .dot(tangent)
            .clamp(T::from_f32(-1.0), T::ONE);
        let transported = if axis_length > tolerance {
            rotate(
                previous.normal,
                axis / axis_length,
                axis_length.atan2(alignment),
            )
        } else if alignment < T::ZERO {
            return Err(PolylineFrameError::TangentReversal);
        } else {
            previous.normal
        };
        let normal = unit(transported - tangent * transported.dot(tangent), tolerance)?;
        frames.push(frame(points[index], tangent, normal, tolerance)?);
    }
    Ok(frames)
}

fn frame<T: FloatScalar>(
    origin: XYZ<T>,
    tangent: XYZ<T>,
    normal: XYZ<T>,
    tolerance: T,
) -> Result<PolylineFrame<T>, PolylineFrameError> {
    let binormal = unit(tangent.cross(normal), tolerance)?;
    Ok(PolylineFrame {
        origin,
        tangent,
        normal,
        binormal,
    })
}

fn unit<T: FloatScalar>(vector: XYZ<T>, tolerance: T) -> Result<XYZ<T>, PolylineFrameError> {
    let length = vector.length();
    if !is_finite(length) {
        return Err(PolylineFrameError::NonFiniteInput);
    }
    if length <= tolerance {
        return Err(PolylineFrameError::DegenerateSegment);
    }
    Ok(vector / length)
}

fn rotate<T: FloatScalar>(vector: XYZ<T>, axis: XYZ<T>, angle: T) -> XYZ<T> {
    let (sine, cosine) = angle.sin_cos();
    vector * cosine + axis.cross(vector) * sine + axis * axis.dot(vector) * (T::ONE - cosine)
}

fn is_finite_point<T: FloatScalar>(point: XYZ<T>) -> bool {
    is_finite(point.x) && is_finite(point.y) && is_finite(point.z)
}
