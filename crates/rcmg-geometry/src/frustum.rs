//! 视锥体数学合同。
//!
//! 视锥只负责平面提取和保守相交判断，不拥有渲染对象或可见性状态。

use core::fmt;

use crate::{AABB, Plane};
use rcmg_core::{Mat4, XYZ as Vec3};

/// 投影矩阵使用的裁剪空间深度范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipDepthRange {
    /// OpenGL 风格的 `-1..=1` 深度范围。
    NegativeOneToOne,
    /// WGPU、Vulkan 和 Direct3D 风格的 `0..=1` 深度范围。
    ZeroToOne,
}

/// 从矩阵提取视锥失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrustumBuildError {
    /// 失败平面索引，顺序为左、右、下、上、近、远。
    pub plane_index: usize,
    /// 稳定诊断代码。
    pub code: &'static str,
}

impl fmt::Display for FrustumBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "视锥平面 {} 提取失败: {}",
            self.plane_index, self.code
        )
    }
}

impl core::error::Error for FrustumBuildError {}

/// 由左、右、下、上、近、远六个有向平面组成的视锥。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frustum {
    /// 左右下上近远六个有向平面，长度与输入坐标使用同一单位。
    pub planes: [Plane; 6],
}

impl Frustum {
    /// 从已经规范化的六个平面创建视锥。
    pub const fn new(planes: [Plane; 6]) -> Self {
        Self { planes }
    }

    /// 使用 OpenGL 深度约定从视图投影矩阵提取视锥。
    /// 新代码应优先调用 [`Self::try_from_matrix_with_depth`] 显式声明后端约定。
    pub fn from_matrix(view_projection: Mat4) -> Self {
        Self::try_from_matrix_with_depth(view_projection, ClipDepthRange::NegativeOneToOne)
            .expect("视图投影矩阵必须能生成有限且非退化的视锥")
    }

    /// 从视图投影矩阵提取视锥，并显式处理退化矩阵。
    pub fn try_from_matrix_with_depth(
        matrix: Mat4,
        depth: ClipDepthRange,
    ) -> Result<Self, FrustumBuildError> {
        // Mat4 按列存储；Gribb-Hartmann 提取使用矩阵行。
        let row_0 = [
            matrix.x_axis.x,
            matrix.y_axis.x,
            matrix.z_axis.x,
            matrix.w_axis.x,
        ];
        let row_1 = [
            matrix.x_axis.y,
            matrix.y_axis.y,
            matrix.z_axis.y,
            matrix.w_axis.y,
        ];
        let row_2 = [
            matrix.x_axis.z,
            matrix.y_axis.z,
            matrix.z_axis.z,
            matrix.w_axis.z,
        ];
        let row_3 = [
            matrix.x_axis.w,
            matrix.y_axis.w,
            matrix.z_axis.w,
            matrix.w_axis.w,
        ];
        let near = match depth {
            ClipDepthRange::NegativeOneToOne => add(row_3, row_2),
            ClipDepthRange::ZeroToOne => row_2,
        };
        let equations = [
            add(row_3, row_0),
            subtract(row_3, row_0),
            add(row_3, row_1),
            subtract(row_3, row_1),
            near,
            subtract(row_3, row_2),
        ];
        let mut planes = [Plane::xy(); 6];
        for (index, equation) in equations.into_iter().enumerate() {
            planes[index] = plane_from_equation(equation, index)?;
        }
        Ok(Self { planes })
    }

    /// 判断点是否位于视锥内部或边界上。
    pub fn contains_point(&self, point: Vec3) -> bool {
        self.planes
            .iter()
            .all(|plane| plane.distance_to_point(point) >= 0.0)
    }

    /// 保守判断球体是否与视锥相交。
    pub fn intersects_sphere(&self, center: Vec3, radius: f32) -> bool {
        self.planes
            .iter()
            .all(|plane| plane.distance_to_point(center) >= -radius)
    }

    /// 保守判断权威 AABB 是否与视锥相交。
    pub fn intersects_aabb(&self, bounds: &AABB) -> bool {
        self.planes.iter().all(|plane| {
            let positive = Vec3::new(
                if plane.normal.x >= 0.0 {
                    bounds.max.x
                } else {
                    bounds.min.x
                },
                if plane.normal.y >= 0.0 {
                    bounds.max.y
                } else {
                    bounds.min.y
                },
                if plane.normal.z >= 0.0 {
                    bounds.max.z
                } else {
                    bounds.min.z
                },
            );
            plane.distance_to_point(positive) >= 0.0
        })
    }
}

fn plane_from_equation(equation: [f32; 4], plane_index: usize) -> Result<Plane, FrustumBuildError> {
    if equation.iter().any(|value| !value.is_finite()) {
        return Err(FrustumBuildError {
            plane_index,
            code: "non_finite_equation",
        });
    }
    // 平面方程同乘正数不改变几何。星球反向深度的远面系数可能小于 1e-8。
    // 用最强法线分量归一化，先消除数量级，避免平方下溢和上溢。
    let scale = equation[0]
        .abs()
        .max(equation[1].abs())
        .max(equation[2].abs());
    if scale == 0.0 {
        return Err(FrustumBuildError {
            plane_index,
            code: "degenerate_normal",
        });
    }
    let normal = Vec3::new(
        equation[0] / scale,
        equation[1] / scale,
        equation[2] / scale,
    );
    let length = normal.length();
    let distance = (f64::from(equation[3]) / (f64::from(scale) * f64::from(length))) as f32;
    if !distance.is_finite() {
        return Err(FrustumBuildError {
            plane_index,
            code: "unrepresentable_distance",
        });
    }
    Ok(Plane::from_normal_distance(normal / length, distance))
}

fn add(left: [f32; 4], right: [f32; 4]) -> [f32; 4] {
    [
        left[0] + right[0],
        left[1] + right[1],
        left[2] + right[2],
        left[3] + right[3],
    ]
}

fn subtract(left: [f32; 4], right: [f32; 4]) -> [f32; 4] {
    [
        left[0] - right[0],
        left[1] - right[1],
        left[2] - right[2],
        left[3] - right[3],
    ]
}

#[cfg(test)]
mod tests;
