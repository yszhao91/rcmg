//! 拔模（Draft）建模特征
//!
//! 拔模是一种常用的制造工艺特征，用于在模具设计中添加拔模角度，
//! 使得零件能够更容易地从模具中脱出。

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 拔模方向
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DraftDirection {
    /// 沿指定方向拔模
    Direction(XYZ<f32>),
    /// 沿曲面法向拔模
    Normal,
}

/// 拔模类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DraftType {
    /// 中性面拔模（从中性面向两侧拔模）
    Neutral,
    /// 分型面拔模（从分型面向一侧拔模）
    Parting,
}

/// 拔模参数
#[derive(Debug, Clone)]
pub struct DraftParams {
    /// 拔模角度（弧度）
    pub angle: f32,
    /// 拔模方向
    pub direction: DraftDirection,
    /// 拔模类型
    pub draft_type: DraftType,
    /// 中性面位置（仅用于中性面拔模）
    pub neutral_plane: Option<(XYZ<f32>, XYZ<f32>)>,
}

impl Default for DraftParams {
    fn default() -> Self {
        Self {
            angle: 0.0,
            direction: DraftDirection::Direction(XYZ::new(0.0, 0.0, 1.0)),
            draft_type: DraftType::Parting,
            neutral_plane: None,
        }
    }
}

/// 拔模错误
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftError {
    /// 无效的拔模角度
    InvalidAngle,
    /// 无效的几何体
    InvalidGeometry,
}

impl core::fmt::Display for DraftError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidAngle => write!(f, "无效的拔模角度"),
            Self::InvalidGeometry => write!(f, "无效的几何体"),
        }
    }
}

/// 对顶点进行拔模操作
///
/// # 参数
/// - `vertices`: 顶点列表
/// - `params`: 拔模参数
///
/// # 返回
/// 拔模后的顶点列表
pub fn draft_vertices(
    vertices: &[XYZ<f32>],
    params: &DraftParams,
) -> Result<Vec<XYZ<f32>>, DraftError> {
    if vertices.is_empty() {
        return Err(DraftError::InvalidGeometry);
    }

    let mut result = vertices.to_vec();

    // 计算拔模方向
    let draft_dir = match params.direction {
        DraftDirection::Direction(dir) => normalize(dir),
        DraftDirection::Normal => XYZ::new(0.0, 0.0, 1.0), // 默认Z方向
    };

    // 根据拔模类型进行拔模
    match params.draft_type {
        DraftType::Neutral => {
            if let Some((neutral_point, neutral_normal)) = params.neutral_plane {
                draft_neutral(
                    &mut result,
                    neutral_point,
                    neutral_normal,
                    draft_dir,
                    params.angle,
                );
            }
        }
        DraftType::Parting => {
            draft_parting(&mut result, draft_dir, params.angle);
        }
    }

    Ok(result)
}

/// 中性面拔模
fn draft_neutral(
    vertices: &mut [XYZ<f32>],
    neutral_point: XYZ<f32>,
    neutral_normal: XYZ<f32>,
    draft_dir: XYZ<f32>,
    angle: f32,
) {
    let tan_angle = angle.tan();
    let neutral_normal = normalize(neutral_normal);

    for vertex in vertices.iter_mut() {
        // 计算顶点到中性面的距离
        let to_vertex = *vertex - neutral_point;
        let distance = dot(to_vertex, neutral_normal);

        // 计算拔模偏移量
        let offset = distance * tan_angle;
        let offset_vec = draft_dir * offset;

        // 应用偏移
        *vertex += offset_vec;
    }
}

/// 分型面拔模
fn draft_parting(vertices: &mut [XYZ<f32>], draft_dir: XYZ<f32>, angle: f32) {
    let tan_angle = angle.tan();

    // 找到最小和最大高度
    let mut min_height = f32::INFINITY;
    let mut max_height = f32::NEG_INFINITY;

    for vertex in vertices.iter() {
        let height = dot(*vertex, draft_dir);
        min_height = min_height.min(height);
        max_height = max_height.max(height);
    }

    // 以最小高度为基准进行拔模
    for vertex in vertices.iter_mut() {
        let height = dot(*vertex, draft_dir);
        let distance = height - min_height;

        // 计算拔模偏移量
        let offset = distance * tan_angle;
        let offset_vec = draft_dir * offset;

        // 应用偏移
        *vertex += offset_vec;
    }
}

/// 向量点积
fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// 向量归一化
fn normalize(v: XYZ<f32>) -> XYZ<f32> {
    let len = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    if len > 1e-6 {
        XYZ::new(v.x / len, v.y / len, v.z / len)
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_draft_parting_simple() {
        // 创建一个简单的立方体顶点
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        let params = DraftParams {
            angle: 5.0_f32.to_radians(),
            direction: DraftDirection::Direction(XYZ::new(0.0, 0.0, 1.0)),
            draft_type: DraftType::Parting,
            neutral_plane: None,
        };

        let result = draft_vertices(&vertices, &params);
        assert!(result.is_ok());

        let drafted = result.unwrap();
        // 底面顶点应该保持不变
        assert_relative_eq!(drafted[0].x, 0.0, epsilon = 1e-5);
        assert_relative_eq!(drafted[0].y, 0.0, epsilon = 1e-5);
        assert_relative_eq!(drafted[0].z, 0.0, epsilon = 1e-5);

        // 顶面顶点应该有偏移（沿Z方向拔模，所以Z坐标应该有变化）
        let offset_magnitude = (drafted[4].x - vertices[4].x).abs()
            + (drafted[4].y - vertices[4].y).abs()
            + (drafted[4].z - vertices[4].z).abs();
        assert!(
            offset_magnitude > 1e-6,
            "Expected draft offset but got {}",
            offset_magnitude
        );
    }

    #[test]
    fn test_draft_neutral_plane() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        // 中性面在 z = 0.5
        let params = DraftParams {
            angle: 5.0_f32.to_radians(),
            direction: DraftDirection::Direction(XYZ::new(0.0, 0.0, 1.0)),
            draft_type: DraftType::Neutral,
            neutral_plane: Some((XYZ::new(0.0, 0.0, 0.5), XYZ::new(0.0, 0.0, 1.0))),
        };

        let result = draft_vertices(&vertices, &params);
        assert!(result.is_ok());
    }

    #[test]
    fn test_draft_zero_angle() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let params = DraftParams {
            angle: 0.0,
            direction: DraftDirection::Direction(XYZ::new(0.0, 0.0, 1.0)),
            draft_type: DraftType::Parting,
            neutral_plane: None,
        };

        let result = draft_vertices(&vertices, &params);
        assert!(result.is_ok());

        let drafted = result.unwrap();
        // 零角度拔模应该保持顶点不变
        for (i, vertex) in drafted.iter().enumerate() {
            assert_relative_eq!(vertex.x, vertices[i].x, epsilon = 1e-5);
            assert_relative_eq!(vertex.y, vertices[i].y, epsilon = 1e-5);
            assert_relative_eq!(vertex.z, vertices[i].z, epsilon = 1e-5);
        }
    }

    #[test]
    fn test_draft_empty_vertices() {
        let vertices: Vec<XYZ<f32>> = Vec::new();

        let params = DraftParams::default();

        let result = draft_vertices(&vertices, &params);
        assert_eq!(result, Err(DraftError::InvalidGeometry));
    }

    #[test]
    fn test_dot_product() {
        let a = XYZ::new(1.0, 0.0, 0.0);
        let b = XYZ::new(0.0, 1.0, 0.0);
        assert_eq!(dot(a, b), 0.0);

        let c = XYZ::new(1.0, 0.0, 0.0);
        let d = XYZ::new(1.0, 0.0, 0.0);
        assert_eq!(dot(c, d), 1.0);
    }

    #[test]
    fn test_normalize() {
        let v = XYZ::new(3.0, 4.0, 0.0);
        let n = normalize(v);

        let len = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
        assert_relative_eq!(len, 1.0, epsilon = 1e-5);
    }

    #[test]
    fn test_draft_direction_x() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let params = DraftParams {
            angle: 5.0_f32.to_radians(),
            direction: DraftDirection::Direction(XYZ::new(1.0, 0.0, 0.0)),
            draft_type: DraftType::Parting,
            neutral_plane: None,
        };

        let result = draft_vertices(&vertices, &params);
        assert!(result.is_ok());

        let drafted = result.unwrap();
        // 沿X方向拔模，X坐标应该有变化
        assert_ne!(drafted[1].x, vertices[1].x);
    }

    #[test]
    fn test_draft_negative_angle() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        let params = DraftParams {
            angle: -5.0_f32.to_radians(),
            direction: DraftDirection::Direction(XYZ::new(0.0, 0.0, 1.0)),
            draft_type: DraftType::Parting,
            neutral_plane: None,
        };

        let result = draft_vertices(&vertices, &params);
        assert!(result.is_ok());

        // 负角度拔模应该向相反方向偏移
        let drafted = result.unwrap();
        let offset_magnitude = (drafted[4].x - vertices[4].x).abs()
            + (drafted[4].y - vertices[4].y).abs()
            + (drafted[4].z - vertices[4].z).abs();
        assert!(
            offset_magnitude > 1e-6,
            "Expected draft offset but got {}",
            offset_magnitude
        );
    }

    #[test]
    fn test_normalize_zero_vector() {
        let v = XYZ::new(0.0, 0.0, 0.0);
        let n = normalize(v);
        // 零向量归一化应该返回零向量
        assert_eq!(n.x, 0.0);
        assert_eq!(n.y, 0.0);
        assert_eq!(n.z, 0.0);
    }

    #[test]
    fn test_draft_neutral_without_plane() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
        ];

        let params = DraftParams {
            angle: 5.0_f32.to_radians(),
            direction: DraftDirection::Direction(XYZ::new(0.0, 0.0, 1.0)),
            draft_type: DraftType::Neutral,
            neutral_plane: None, // 中性面拔模但未提供中性面
        };

        let result = draft_vertices(&vertices, &params);
        assert!(result.is_ok());

        // 没有中性面时应该保持顶点不变
        let drafted = result.unwrap();
        for (i, vertex) in drafted.iter().enumerate() {
            assert_relative_eq!(vertex.x, vertices[i].x, epsilon = 1e-5);
            assert_relative_eq!(vertex.y, vertices[i].y, epsilon = 1e-5);
            assert_relative_eq!(vertex.z, vertices[i].z, epsilon = 1e-5);
        }
    }
}
