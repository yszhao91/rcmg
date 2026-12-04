//! 阵列特征（Pattern）
//!
//! 提供线性阵列、圆形阵列和路径阵列功能。

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 阵列类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PatternType {
    /// 线性阵列
    Linear,
    /// 圆形阵列
    Circular,
    /// 路径阵列
    Path,
}

/// 线性阵列参数
#[derive(Debug, Clone)]
pub struct LinearPatternParams {
    /// X 方向数量
    pub count_x: usize,
    /// Y 方向数量
    pub count_y: usize,
    /// Z 方向数量
    pub count_z: usize,
    /// X 方向间距
    pub spacing_x: f32,
    /// Y 方向间距
    pub spacing_y: f32,
    /// Z 方向间距
    pub spacing_z: f32,
}

impl Default for LinearPatternParams {
    fn default() -> Self {
        Self {
            count_x: 1,
            count_y: 1,
            count_z: 1,
            spacing_x: 1.0,
            spacing_y: 1.0,
            spacing_z: 1.0,
        }
    }
}

/// 圆形阵列参数
#[derive(Debug, Clone)]
pub struct CircularPatternParams {
    /// 阵列数量
    pub count: usize,
    /// 旋转轴
    pub axis: XYZ<f32>,
    /// 旋转中心
    pub center: XYZ<f32>,
    /// 总旋转角度（弧度）
    pub total_angle: f32,
}

impl Default for CircularPatternParams {
    fn default() -> Self {
        Self {
            count: 1,
            axis: XYZ::new(0.0, 0.0, 1.0),
            center: XYZ::new(0.0, 0.0, 0.0),
            total_angle: core::f32::consts::TAU, // 360度
        }
    }
}

/// 路径阵列参数
#[derive(Debug, Clone)]
pub struct PathPatternParams {
    /// 阵列数量
    pub count: usize,
    /// 路径点
    pub path: Vec<XYZ<f32>>,
    /// 是否将种子局部+X轴以最小转角对齐路径入段切向。
    pub align_to_path: bool,
}

/// 阵列错误
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternError {
    /// 无效的参数
    InvalidParams,
    /// 无效的几何体
    InvalidGeometry,
    /// 路径点不足
    InsufficientPathPoints,
}

impl core::fmt::Display for PatternError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidParams => write!(f, "无效的阵列参数"),
            Self::InvalidGeometry => write!(f, "无效的几何体"),
            Self::InsufficientPathPoints => write!(f, "路径点不足"),
        }
    }
}

/// 线性阵列
pub fn linear_pattern(
    vertices: &[XYZ<f32>],
    params: &LinearPatternParams,
) -> Result<Vec<XYZ<f32>>, PatternError> {
    if vertices.is_empty() {
        return Err(PatternError::InvalidGeometry);
    }

    if params.count_x == 0 || params.count_y == 0 || params.count_z == 0 {
        return Err(PatternError::InvalidParams);
    }

    let mut result = Vec::new();

    for iz in 0..params.count_z {
        for iy in 0..params.count_y {
            for ix in 0..params.count_x {
                let offset = XYZ::new(
                    ix as f32 * params.spacing_x,
                    iy as f32 * params.spacing_y,
                    iz as f32 * params.spacing_z,
                );

                for vertex in vertices {
                    result.push(*vertex + offset);
                }
            }
        }
    }

    Ok(result)
}

/// 圆形阵列
pub fn circular_pattern(
    vertices: &[XYZ<f32>],
    params: &CircularPatternParams,
) -> Result<Vec<XYZ<f32>>, PatternError> {
    if vertices.is_empty() {
        return Err(PatternError::InvalidGeometry);
    }

    if params.count == 0 {
        return Err(PatternError::InvalidParams);
    }

    let mut result = Vec::new();
    let axis = normalize(params.axis);
    let angle_step = params.total_angle / params.count as f32;

    for i in 0..params.count {
        let angle = i as f32 * angle_step;

        for vertex in vertices {
            // 将顶点平移到旋转中心
            let v = *vertex - params.center;
            // 绕轴旋转
            let rotated = rotate_around_axis(v, axis, angle);
            // 平移回去
            result.push(rotated + params.center);
        }
    }

    Ok(result)
}

#[path = "pattern/path.rs"]
mod path;
pub use path::path_pattern;

/// 向量长度
fn length(v: XYZ<f32>) -> f32 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}

/// 向量归一化
fn normalize(v: XYZ<f32>) -> XYZ<f32> {
    let len = length(v);
    if len > 1e-6 {
        XYZ::new(v.x / len, v.y / len, v.z / len)
    } else {
        v
    }
}

/// 绕轴旋转向量
fn rotate_around_axis(v: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let one_minus_cos = 1.0 - cos_a;

    // Rodrigues 旋转公式
    let term1 = v * cos_a;
    let term2 = cross(axis, v) * sin_a;
    let term3 = axis * dot(axis, v) * one_minus_cos;

    term1 + term2 + term3
}

/// 向量点积
fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// 向量叉积
fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

#[cfg(test)]
#[path = "pattern/tests.rs"]
mod tests;
