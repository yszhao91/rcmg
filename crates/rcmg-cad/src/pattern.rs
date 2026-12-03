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
    /// 是否沿路径方向对齐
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

/// 路径阵列
pub fn path_pattern(
    vertices: &[XYZ<f32>],
    params: &PathPatternParams,
) -> Result<Vec<XYZ<f32>>, PatternError> {
    if vertices.is_empty() {
        return Err(PatternError::InvalidGeometry);
    }

    if params.count == 0 {
        return Err(PatternError::InvalidParams);
    }

    if params.path.len() < 2 {
        return Err(PatternError::InsufficientPathPoints);
    }

    let mut result = Vec::new();

    // 计算路径总长度
    let mut path_lengths = Vec::new();
    let mut total_length = 0.0;
    path_lengths.push(0.0);

    for i in 1..params.path.len() {
        let segment_length = length(params.path[i] - params.path[i - 1]);
        total_length += segment_length;
        path_lengths.push(total_length);
    }

    // 沿路径分布实例
    for i in 0..params.count {
        let t = if params.count == 1 {
            0.0
        } else {
            i as f32 / (params.count - 1) as f32
        };
        let target_length = t * total_length;

        // 找到对应的路径段
        let mut segment_idx = 0;
        for j in 0..path_lengths.len() - 1 {
            if target_length >= path_lengths[j] && target_length <= path_lengths[j + 1] {
                segment_idx = j;
                break;
            }
        }

        // 在路径段内插值
        let segment_start = params.path[segment_idx];
        let segment_end = params.path[segment_idx + 1];
        let segment_length = path_lengths[segment_idx + 1] - path_lengths[segment_idx];
        let local_t = if segment_length > 1e-6 {
            (target_length - path_lengths[segment_idx]) / segment_length
        } else {
            0.0
        };

        let position = segment_start + (segment_end - segment_start) * local_t;

        // 计算变换
        if params.align_to_path {
            let _direction = normalize(segment_end - segment_start);
            // 简化：只平移，不旋转
            for vertex in vertices {
                result.push(*vertex + position);
            }
        } else {
            for vertex in vertices {
                result.push(*vertex + position);
            }
        }
    }

    Ok(result)
}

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
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_linear_pattern_1d() {
        let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

        let params = LinearPatternParams {
            count_x: 3,
            count_y: 1,
            count_z: 1,
            spacing_x: 1.0,
            spacing_y: 0.0,
            spacing_z: 0.0,
        };

        let result = linear_pattern(&vertices, &params);
        assert!(result.is_ok());

        let patterned = result.unwrap();
        assert_eq!(patterned.len(), 3);
        assert_relative_eq!(patterned[0].x, 0.0, epsilon = 1e-5);
        assert_relative_eq!(patterned[1].x, 1.0, epsilon = 1e-5);
        assert_relative_eq!(patterned[2].x, 2.0, epsilon = 1e-5);
    }

    #[test]
    fn test_linear_pattern_2d() {
        let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

        let params = LinearPatternParams {
            count_x: 2,
            count_y: 2,
            count_z: 1,
            spacing_x: 1.0,
            spacing_y: 1.0,
            spacing_z: 0.0,
        };

        let result = linear_pattern(&vertices, &params);
        assert!(result.is_ok());

        let patterned = result.unwrap();
        assert_eq!(patterned.len(), 4);
    }

    #[test]
    fn test_linear_pattern_3d() {
        let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

        let params = LinearPatternParams {
            count_x: 2,
            count_y: 2,
            count_z: 2,
            spacing_x: 1.0,
            spacing_y: 1.0,
            spacing_z: 1.0,
        };

        let result = linear_pattern(&vertices, &params);
        assert!(result.is_ok());

        let patterned = result.unwrap();
        assert_eq!(patterned.len(), 8);
    }

    #[test]
    fn test_circular_pattern() {
        let vertices = vec![XYZ::new(1.0, 0.0, 0.0)];

        let params = CircularPatternParams {
            count: 4,
            axis: XYZ::new(0.0, 0.0, 1.0),
            center: XYZ::new(0.0, 0.0, 0.0),
            total_angle: core::f32::consts::TAU,
        };

        let result = circular_pattern(&vertices, &params);
        assert!(result.is_ok());

        let patterned = result.unwrap();
        assert_eq!(patterned.len(), 4);

        // 第一个点应该在 (1, 0, 0)
        assert_relative_eq!(patterned[0].x, 1.0, epsilon = 1e-5);
        assert_relative_eq!(patterned[0].y, 0.0, epsilon = 1e-5);

        // 第二个点应该在 (0, 1, 0) 附近（90度旋转）
        assert_relative_eq!(patterned[1].x, 0.0, epsilon = 1e-5);
        assert_relative_eq!(patterned[1].y, 1.0, epsilon = 1e-5);
    }

    #[test]
    fn test_circular_pattern_partial() {
        let vertices = vec![XYZ::new(1.0, 0.0, 0.0)];

        let params = CircularPatternParams {
            count: 3,
            axis: XYZ::new(0.0, 0.0, 1.0),
            center: XYZ::new(0.0, 0.0, 0.0),
            total_angle: core::f32::consts::PI, // 180度
        };

        let result = circular_pattern(&vertices, &params);
        assert!(result.is_ok());

        let patterned = result.unwrap();
        assert_eq!(patterned.len(), 3);
    }

    #[test]
    fn test_path_pattern() {
        let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

        let params = PathPatternParams {
            count: 3,
            path: vec![
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(2.0, 0.0, 0.0),
            ],
            align_to_path: false,
        };

        let result = path_pattern(&vertices, &params);
        assert!(result.is_ok());

        let patterned = result.unwrap();
        assert_eq!(patterned.len(), 3);
    }

    #[test]
    fn test_path_pattern_insufficient_points() {
        let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

        let params = PathPatternParams {
            count: 3,
            path: vec![XYZ::new(0.0, 0.0, 0.0)],
            align_to_path: false,
        };

        let result = path_pattern(&vertices, &params);
        assert_eq!(result, Err(PatternError::InsufficientPathPoints));
    }

    #[test]
    fn test_linear_pattern_empty_vertices() {
        let vertices: Vec<XYZ<f32>> = Vec::new();
        let params = LinearPatternParams::default();

        let result = linear_pattern(&vertices, &params);
        assert_eq!(result, Err(PatternError::InvalidGeometry));
    }

    #[test]
    fn test_circular_pattern_empty_vertices() {
        let vertices: Vec<XYZ<f32>> = Vec::new();
        let params = CircularPatternParams::default();

        let result = circular_pattern(&vertices, &params);
        assert_eq!(result, Err(PatternError::InvalidGeometry));
    }

    #[test]
    fn test_normalize() {
        let v = XYZ::new(3.0, 4.0, 0.0);
        let n = normalize(v);

        let len = length(n);
        assert_relative_eq!(len, 1.0, epsilon = 1e-5);
    }
}
