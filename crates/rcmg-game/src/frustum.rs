//! 视锥体数学合同。
//!
//! 视锥只负责平面提取和保守相交判断，不拥有渲染对象或可见性状态。

use core::fmt;

use crate::{Mat4, Plane, Vec3, AABB};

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

impl std::error::Error for FrustumBuildError {}

/// 由左、右、下、上、近、远六个有向平面组成的视锥。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frustum {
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
    let normal = Vec3::new(equation[0], equation[1], equation[2]);
    let length = normal.length();
    if length <= 1.0e-8 {
        return Err(FrustumBuildError {
            plane_index,
            code: "degenerate_normal",
        });
    }
    Ok(Plane::from_normal_distance(
        normal / length,
        equation[3] / length,
    ))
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
mod tests {
    use super::*;

    #[test]
    fn identity_matrix_preserves_plane_offsets() {
        let frustum =
            Frustum::try_from_matrix_with_depth(Mat4::identity(), ClipDepthRange::NegativeOneToOne)
                .expect("单位矩阵应生成标准裁剪立方体");
        assert!(frustum.contains_point(Vec3::new(0.5, -0.5, 0.5)));
        assert!(!frustum.contains_point(Vec3::new(1.5, 0.0, 0.0)));
        assert!(!frustum.contains_point(Vec3::new(0.0, 0.0, -1.5)));
    }

    #[test]
    fn zero_to_one_depth_rejects_negative_clip_z() {
        let frustum =
            Frustum::try_from_matrix_with_depth(Mat4::identity(), ClipDepthRange::ZeroToOne)
                .expect("单位矩阵应生成 WGPU 裁剪体");
        assert!(frustum.contains_point(Vec3::new(0.0, 0.0, 0.5)));
        assert!(!frustum.contains_point(Vec3::new(0.0, 0.0, -0.1)));
    }

    #[test]
    fn aabb_and_sphere_tests_share_the_same_planes() {
        let frustum = Frustum::from_matrix(Mat4::identity());
        let inside = AABB::new(Vec3::splat(-0.5), Vec3::splat(0.5));
        let outside = AABB::new(Vec3::splat(2.0), Vec3::splat(3.0));
        assert!(frustum.intersects_aabb(&inside));
        assert!(!frustum.intersects_aabb(&outside));
        assert!(frustum.intersects_sphere(Vec3::ZERO, 0.5));
        assert!(!frustum.intersects_sphere(Vec3::splat(3.0), 0.25));
    }

    #[test]
    fn degenerate_matrix_returns_structured_error() {
        let error =
            Frustum::try_from_matrix_with_depth(Mat4::zero(), ClipDepthRange::NegativeOneToOne)
                .expect_err("零矩阵不能生成视锥");
        assert_eq!(error.plane_index, 0);
        assert_eq!(error.code, "degenerate_normal");
    }
}
