//! 镜像特征
//!
//! 提供几何体的镜像变换功能

use rcmg_core::{RcmgError, Result, XYZ};
use rcmg_geometry::Plane;

/// 关于平面镜像顶点
///
/// # 参数
/// - `vertices`: 输入顶点数组
/// - `plane`: 镜像平面
///
/// # 返回
/// 镜像后的顶点数组
pub fn mirror_plane(vertices: &[XYZ<f32>], plane: &Plane<f32>) -> Result<Vec<XYZ<f32>>> {
    if vertices.is_empty() {
        return Err(RcmgError::EmptyInput);
    }

    let n = plane.normal;

    // 检查法向量是否有效（不是 NaN）
    if n.x.is_nan() || n.y.is_nan() || n.z.is_nan() {
        return Err(RcmgError::ZeroVector);
    }

    let n_len_sq = n.x * n.x + n.y * n.y + n.z * n.z;

    if n_len_sq < 1e-10 {
        return Err(RcmgError::ZeroVector);
    }

    let mut result = Vec::with_capacity(vertices.len());

    for v in vertices {
        // 计算点到平面的距离
        let dist = plane.distance_to_point(*v);

        // 镜像公式：v' = v - 2 * dist * n
        let mirrored = XYZ::new(
            v.x - 2.0 * dist * n.x,
            v.y - 2.0 * dist * n.y,
            v.z - 2.0 * dist * n.z,
        );
        result.push(mirrored);
    }

    Ok(result)
}

/// 关于点镜像顶点（中心对称）
///
/// # 参数
/// - `vertices`: 输入顶点数组
/// - `center`: 镜像中心点
///
/// # 返回
/// 镜像后的顶点数组
pub fn mirror_point(vertices: &[XYZ<f32>], center: XYZ<f32>) -> Result<Vec<XYZ<f32>>> {
    if vertices.is_empty() {
        return Err(RcmgError::EmptyInput);
    }

    let result = vertices
        .iter()
        .map(|v| XYZ {
            x: 2.0 * center.x - v.x,
            y: 2.0 * center.y - v.y,
            z: 2.0 * center.z - v.z,
        })
        .collect();

    Ok(result)
}

/// 关于轴镜像顶点（旋转180度）
///
/// # 参数
/// - `vertices`: 输入顶点数组
/// - `axis_point`: 轴上的点
/// - `axis_direction`: 轴方向向量
///
/// # 返回
/// 镜像后的顶点数组
pub fn mirror_axis(
    vertices: &[XYZ<f32>],
    axis_point: XYZ<f32>,
    axis_direction: XYZ<f32>,
) -> Result<Vec<XYZ<f32>>> {
    if vertices.is_empty() {
        return Err(RcmgError::EmptyInput);
    }

    let d = axis_direction;
    let d_len_sq = d.x * d.x + d.y * d.y + d.z * d.z;

    if d_len_sq < 1e-10 {
        return Err(RcmgError::ZeroVector);
    }

    let mut result = Vec::with_capacity(vertices.len());

    for v in vertices {
        // 计算点到轴的投影
        let diff = XYZ {
            x: v.x - axis_point.x,
            y: v.y - axis_point.y,
            z: v.z - axis_point.z,
        };

        let t = (diff.x * d.x + diff.y * d.y + diff.z * d.z) / d_len_sq;

        let proj = XYZ {
            x: axis_point.x + t * d.x,
            y: axis_point.y + t * d.y,
            z: axis_point.z + t * d.z,
        };

        // 镜像公式: v' = 2 * proj - v
        result.push(XYZ {
            x: 2.0 * proj.x - v.x,
            y: 2.0 * proj.y - v.y,
            z: 2.0 * proj.z - v.z,
        });
    }

    Ok(result)
}

/// 关于 XY 平面镜像（z = 0）
pub fn mirror_xy(vertices: &[XYZ<f32>]) -> Result<Vec<XYZ<f32>>> {
    mirror_plane(vertices, &Plane::xy())
}

/// 关于 YZ 平面镜像（x = 0）
pub fn mirror_yz(vertices: &[XYZ<f32>]) -> Result<Vec<XYZ<f32>>> {
    mirror_plane(vertices, &Plane::yz())
}

/// 关于 XZ 平面镜像（y = 0）
pub fn mirror_xz(vertices: &[XYZ<f32>]) -> Result<Vec<XYZ<f32>>> {
    mirror_plane(vertices, &Plane::xz())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mirror_xy_plane() {
        let vertices = vec![
            XYZ {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            XYZ {
                x: -1.0,
                y: -2.0,
                z: 5.0,
            },
        ];

        let result = mirror_xy(&vertices).unwrap();

        assert_eq!(result.len(), 2);
        assert!((result[0].x - 1.0).abs() < 1e-6);
        assert!((result[0].y - 2.0).abs() < 1e-6);
        assert!((result[0].z - (-3.0)).abs() < 1e-6);

        assert!((result[1].x - (-1.0)).abs() < 1e-6);
        assert!((result[1].y - (-2.0)).abs() < 1e-6);
        assert!((result[1].z - (-5.0)).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_yz_plane() {
        let vertices = vec![XYZ {
            x: 3.0,
            y: 2.0,
            z: 1.0,
        }];

        let result = mirror_yz(&vertices).unwrap();

        assert_eq!(result.len(), 1);
        assert!((result[0].x - (-3.0)).abs() < 1e-6);
        assert!((result[0].y - 2.0).abs() < 1e-6);
        assert!((result[0].z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_xz_plane() {
        let vertices = vec![XYZ {
            x: 1.0,
            y: 3.0,
            z: 2.0,
        }];

        let result = mirror_xz(&vertices).unwrap();

        assert_eq!(result.len(), 1);
        assert!((result[0].x - 1.0).abs() < 1e-6);
        assert!((result[0].y - (-3.0)).abs() < 1e-6);
        assert!((result[0].z - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_custom_plane() {
        let vertices = vec![XYZ {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }];

        let plane = Plane::yz();

        let result = mirror_plane(&vertices, &plane).unwrap();

        assert_eq!(result.len(), 1);
        assert!((result[0].x - (-1.0)).abs() < 1e-6);
        assert!((result[0].y - 0.0).abs() < 1e-6);
        assert!((result[0].z - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_point() {
        let vertices = vec![
            XYZ {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            XYZ {
                x: -1.0,
                y: -2.0,
                z: -3.0,
            },
        ];

        let center = XYZ {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let result = mirror_point(&vertices, center).unwrap();

        assert_eq!(result.len(), 2);
        assert!((result[0].x - (-1.0)).abs() < 1e-6);
        assert!((result[0].y - (-2.0)).abs() < 1e-6);
        assert!((result[0].z - (-3.0)).abs() < 1e-6);

        assert!((result[1].x - 1.0).abs() < 1e-6);
        assert!((result[1].y - 2.0).abs() < 1e-6);
        assert!((result[1].z - 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_axis_z() {
        let vertices = vec![XYZ {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }];

        let axis_point = XYZ {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let axis_direction = XYZ {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };

        let result = mirror_axis(&vertices, axis_point, axis_direction).unwrap();

        assert_eq!(result.len(), 1);
        assert!((result[0].x - (-1.0)).abs() < 1e-6);
        assert!((result[0].y - 0.0).abs() < 1e-6);
        assert!((result[0].z - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_empty_input() {
        let vertices: Vec<XYZ<f32>> = vec![];
        let result = mirror_xy(&vertices);
        assert_eq!(result, Err(RcmgError::EmptyInput));
    }

    #[test]
    fn test_mirror_offset_plane() {
        let vertices = vec![XYZ {
            x: 0.0,
            y: 0.0,
            z: 5.0,
        }];

        let plane = Plane::new(XYZ::new(0.0, 0.0, 2.0), XYZ::new(0.0, 0.0, 1.0));

        let result = mirror_plane(&vertices, &plane).unwrap();

        assert_eq!(result.len(), 1);
        assert!((result[0].x - 0.0).abs() < 1e-6);
        assert!((result[0].y - 0.0).abs() < 1e-6);
        assert!((result[0].z - (-1.0)).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_point_offset() {
        let vertices = vec![XYZ {
            x: 5.0,
            y: 5.0,
            z: 5.0,
        }];

        let center = XYZ {
            x: 2.0,
            y: 3.0,
            z: 4.0,
        };
        let result = mirror_point(&vertices, center).unwrap();

        assert_eq!(result.len(), 1);
        assert!((result[0].x - (-1.0)).abs() < 1e-6);
        assert!((result[0].y - 1.0).abs() < 1e-6);
        assert!((result[0].z - 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_mirror_axis_offset() {
        let vertices = vec![XYZ {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        }];

        let axis_point = XYZ {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        let axis_direction = XYZ {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };

        let result = mirror_axis(&vertices, axis_point, axis_direction).unwrap();

        assert_eq!(result.len(), 1);
        assert!((result[0].x - 0.0).abs() < 1e-6);
        assert!((result[0].y - 0.0).abs() < 1e-6);
        assert!((result[0].z - 0.0).abs() < 1e-6);
    }
}
