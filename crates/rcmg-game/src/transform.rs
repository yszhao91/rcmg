//! Transform 系统

use crate::{Mat4, Quat, Vec3};

/// 3D 变换组件（TRS 分解）
///
/// # 设计理念
///
/// - 使用 TRS（Translation-Rotation-Scale）分解存储
/// - 避免直接存储矩阵（便于插值）
/// - 提供高效的矩阵转换
///
/// # 示例
///
/// ```
/// use rcmg_game::{Transform, Vec3, Quat};
///
/// let mut transform = Transform::IDENTITY;
/// transform.translation = Vec3::new(1.0, 2.0, 3.0);
/// transform.rotation = Quat::from_rotation_y(std::f32::consts::PI / 2.0);
/// transform.scale = Vec3::new(2.0, 2.0, 2.0);
///
/// let matrix = transform.to_matrix();
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// 平移
    pub translation: Vec3,
    /// 旋转（四元数）
    pub rotation: Quat<f32>,
    /// 缩放
    pub scale: Vec3,
}

impl Transform {
    /// 单位变换（无变换）
    pub const IDENTITY: Self = Self {
        translation: Vec3::new(0.0, 0.0, 0.0),
        rotation: Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
        scale: Vec3::new(1.0, 1.0, 1.0),
    };

    /// 创建新变换
    #[inline]
    pub fn new(translation: Vec3, rotation: Quat<f32>, scale: Vec3) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }

    /// 从位置创建
    #[inline]
    pub fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            ..Self::IDENTITY
        }
    }

    /// 从旋转创建
    #[inline]
    pub fn from_rotation(rotation: Quat<f32>) -> Self {
        Self {
            rotation,
            ..Self::IDENTITY
        }
    }

    /// 从缩放创建
    #[inline]
    pub fn from_scale(scale: Vec3) -> Self {
        Self {
            scale,
            ..Self::IDENTITY
        }
    }

    /// 转换为 4x4 矩阵
    #[inline]
    pub fn to_matrix(&self) -> Mat4<f32> {
        let rotation_matrix = self.rotation.to_mat4();
        let scale_matrix = Mat4::from_scale(self.scale);
        let translation_matrix = Mat4::from_translation(self.translation);
        translation_matrix * rotation_matrix * scale_matrix
    }

    /// 变换点（应用平移、旋转、缩放）
    #[inline]
    pub fn transform_point(&self, point: Vec3) -> Vec3 {
        let scaled = Vec3::new(
            point.x * self.scale.x,
            point.y * self.scale.y,
            point.z * self.scale.z,
        );
        self.rotation.mul_vec3(scaled) + self.translation
    }

    /// 变换向量（应用旋转、缩放，不应用平移）
    #[inline]
    pub fn transform_vector(&self, vec: Vec3) -> Vec3 {
        let scaled = Vec3::new(
            vec.x * self.scale.x,
            vec.y * self.scale.y,
            vec.z * self.scale.z,
        );
        self.rotation.mul_vec3(scaled)
    }

    /// 变换方向（应用旋转，归一化，不应用平移和缩放）
    #[inline]
    pub fn transform_direction(&self, dir: Vec3) -> Vec3 {
        self.rotation.mul_vec3(dir).normalize()
    }

    /// 组合变换（self * other）
    #[inline]
    pub fn mul_transform(&self, other: &Transform) -> Transform {
        Transform {
            translation: self.transform_point(other.translation),
            rotation: self.rotation * other.rotation,
            scale: Vec3::new(
                self.scale.x * other.scale.x,
                self.scale.y * other.scale.y,
                self.scale.z * other.scale.z,
            ),
        }
    }

    /// 逆变换
    #[inline]
    pub fn inverse(&self) -> Transform {
        let inv_rotation = self.rotation.conjugate();
        let inv_scale = Vec3::new(1.0 / self.scale.x, 1.0 / self.scale.y, 1.0 / self.scale.z);
        let neg_translation = Vec3::new(
            -self.translation.x,
            -self.translation.y,
            -self.translation.z,
        );
        let scaled_translation = Vec3::new(
            neg_translation.x * inv_scale.x,
            neg_translation.y * inv_scale.y,
            neg_translation.z * inv_scale.z,
        );
        let inv_translation = inv_rotation.mul_vec3(scaled_translation);
        Transform {
            translation: inv_translation,
            rotation: inv_rotation,
            scale: inv_scale,
        }
    }

    /// 线性插值
    #[inline]
    pub fn lerp(&self, other: &Transform, t: f32) -> Transform {
        Transform {
            translation: self.translation.lerp(other.translation, t),
            rotation: self.rotation.lerp(other.rotation, t),
            scale: self.scale.lerp(other.scale, t),
        }
    }

    /// 球面插值（旋转使用 Slerp）
    #[inline]
    pub fn slerp(&self, other: &Transform, t: f32) -> Transform {
        Transform {
            translation: self.translation.lerp(other.translation, t),
            rotation: self.rotation.slerp(other.rotation, t),
            scale: self.scale.lerp(other.scale, t),
        }
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let t = Transform::IDENTITY;
        let point = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(t.transform_point(point), point);
    }

    #[test]
    fn test_translation() {
        let t = Transform::from_translation(Vec3::new(10.0, 20.0, 30.0));
        let point = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(t.transform_point(point), Vec3::new(11.0, 22.0, 33.0));
    }

    #[test]
    fn test_scale() {
        let t = Transform::from_scale(Vec3::new(2.0, 3.0, 4.0));
        let point = Vec3::new(1.0, 1.0, 1.0);
        assert_eq!(t.transform_point(point), Vec3::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn test_rotation() {
        use std::f32::consts::PI;
        let t = Transform::from_rotation(Quat::from_rotation_z(PI / 2.0));
        let point = Vec3::new(1.0, 0.0, 0.0);
        let result = t.transform_point(point);
        assert!(result.x.abs() < 1e-6);
        assert!((result.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_inverse() {
        let t = Transform::new(
            Vec3::new(1.0, 2.0, 3.0),
            Quat::from_rotation_y(0.5),
            Vec3::new(2.0, 2.0, 2.0),
        );
        let inv = t.inverse();
        let point = Vec3::new(5.0, 6.0, 7.0);
        let transformed = t.transform_point(point);
        let back = inv.transform_point(transformed);
        assert!((back.x - point.x).abs() < 1e-5);
        assert!((back.y - point.y).abs() < 1e-5);
        assert!((back.z - point.z).abs() < 1e-5);
    }

    #[test]
    fn test_lerp() {
        let t1 = Transform::from_translation(Vec3::new(0.0, 0.0, 0.0));
        let t2 = Transform::from_translation(Vec3::new(10.0, 10.0, 10.0));
        let t = t1.lerp(&t2, 0.5);
        assert_eq!(t.translation, Vec3::new(5.0, 5.0, 5.0));
    }
}
