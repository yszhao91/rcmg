//! 双四元数模块
//!
//! 提供双四元数（Dual Quaternion）用于骨骼动画和刚体变换
//! 双四元数可以同时表示旋转和平移，避免线性混合蒙皮（LBS）的糖果包装问题

use crate::{Quat, Vec3};

/// 双四元数
///
/// 由实部（real）和对偶部（dual）组成
/// real 表示旋转，dual 表示平移
#[derive(Debug, Clone, Copy)]
pub struct DualQuat {
    pub real: Quat,
    pub dual: Quat,
}

impl DualQuat {
    /// 创建单位双四元数（无旋转无平移）
    pub fn identity() -> Self {
        Self {
            real: Quat::IDENTITY,
            dual: Quat::from_xyzw(0.0, 0.0, 0.0, 0.0),
        }
    }

    /// 从旋转和平移创建双四元数
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_game::dual_quat::DualQuat;
    /// use rcmg_game::{Quat, Vec3};
    ///
    /// let rotation = Quat::IDENTITY;
    /// let translation = Vec3::new(1.0, 2.0, 3.0);
    /// let dq = DualQuat::from_rotation_translation(rotation, translation);
    /// ```
    pub fn from_rotation_translation(rotation: Quat, translation: Vec3) -> Self {
        let t = Quat::from_xyzw(translation.x, translation.y, translation.z, 0.0);
        let dual = (t * rotation) * 0.5;

        Self {
            real: rotation,
            dual,
        }
    }

    /// 从旋转创建双四元数（无平移）
    pub fn from_rotation(rotation: Quat) -> Self {
        Self {
            real: rotation,
            dual: Quat::from_xyzw(0.0, 0.0, 0.0, 0.0),
        }
    }

    /// 从平移创建双四元数（无旋转）
    pub fn from_translation(translation: Vec3) -> Self {
        let t = Quat::from_xyzw(translation.x, translation.y, translation.z, 0.0);
        let dual = t * 0.5;

        Self {
            real: Quat::IDENTITY,
            dual,
        }
    }

    /// 提取旋转部分
    pub fn rotation(&self) -> Quat {
        self.real
    }

    /// 提取平移部分
    pub fn translation(&self) -> Vec3 {
        let t = (self.dual * 2.0) * self.real.conjugate();
        Vec3::new(t.x, t.y, t.z)
    }

    /// 双四元数乘法
    ///
    /// 用于组合变换
    pub fn mul(&self, other: &DualQuat) -> DualQuat {
        DualQuat {
            real: self.real * other.real,
            dual: self.real * other.dual + self.dual * other.real,
        }
    }

    /// 归一化双四元数
    ///
    /// 确保双四元数表示有效的刚体变换
    pub fn normalize(&self) -> Self {
        let mag = self.real.length();

        if mag < 1e-8 {
            return Self::identity();
        }

        let inv_mag = 1.0 / mag;

        Self {
            real: self.real * inv_mag,
            dual: self.dual * inv_mag,
        }
    }

    /// 双四元数共轭
    pub fn conjugate(&self) -> Self {
        Self {
            real: self.real.conjugate(),
            dual: self.dual.conjugate(),
        }
    }

    /// 变换点
    ///
    /// 应用旋转和平移到点
    pub fn transform_point(&self, point: Vec3) -> Vec3 {
        let rotation = self.rotation();
        let translation = self.translation();

        rotation.mul_vec3(point) + translation
    }

    /// 变换向量（只应用旋转，不应用平移）
    pub fn transform_vector(&self, vector: Vec3) -> Vec3 {
        self.rotation().mul_vec3(vector)
    }

    /// 双四元数线性混合（DLB - Dual Quaternion Linear Blending）
    ///
    /// 用于骨骼动画的蒙皮
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_game::dual_quat::DualQuat;
    /// use rcmg_game::{Quat, Vec3};
    ///
    /// let dq1 = DualQuat::from_translation(Vec3::new(0.0, 0.0, 0.0));
    /// let dq2 = DualQuat::from_translation(Vec3::new(1.0, 0.0, 0.0));
    ///
    /// let blended = DualQuat::blend(&[dq1, dq2], &[0.5, 0.5]);
    /// ```
    pub fn blend(dual_quats: &[DualQuat], weights: &[f32]) -> DualQuat {
        if dual_quats.is_empty() || weights.is_empty() {
            return Self::identity();
        }

        let mut result_real = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);
        let mut result_dual = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);

        // 确保所有四元数在同一半球（避免旋转走最长路径）
        let reference = dual_quats[0].real;

        for i in 0..dual_quats.len().min(weights.len()) {
            let mut dq = dual_quats[i];
            let weight = weights[i];

            // 如果点积为负，翻转四元数
            if dq.real.dot(reference) < 0.0 {
                dq.real = dq.real * -1.0;
                dq.dual = dq.dual * -1.0;
            }

            result_real = result_real + dq.real * weight;
            result_dual = result_dual + dq.dual * weight;
        }

        DualQuat {
            real: result_real,
            dual: result_dual,
        }
        .normalize()
    }

    /// 双四元数球面线性插值（ScLERP）
    ///
    /// 在两个双四元数之间进行平滑插值
    pub fn slerp(&self, other: &DualQuat, t: f32) -> DualQuat {
        let mut other = *other;

        // 确保在同一半球
        if self.real.dot(other.real) < 0.0 {
            other.real = other.real * -1.0;
            other.dual = other.dual * -1.0;
        }

        let real = self.real.slerp(other.real, t);

        // 对偶部分的插值
        let dual = self.dual * (1.0 - t) + other.dual * t;

        DualQuat { real, dual }.normalize()
    }

    /// 逆变换
    pub fn inverse(&self) -> Self {
        let conj_real = self.real.conjugate();
        let inv_dual = (conj_real * self.dual * -1.0) * conj_real;

        Self {
            real: conj_real,
            dual: inv_dual,
        }
    }
}

impl Default for DualQuat {
    fn default() -> Self {
        Self::identity()
    }
}

/// 骨骼蒙皮辅助函数
///
/// 使用双四元数进行蒙皮，避免线性混合蒙皮的糖果包装问题
///
/// # 参数
///
/// - `vertex`: 顶点位置
/// - `bone_transforms`: 骨骼变换（双四元数）
/// - `bone_indices`: 影响该顶点的骨骼索引
/// - `bone_weights`: 对应的骨骼权重
///
/// # 返回
///
/// 变换后的顶点位置
pub fn skin_vertex(
    vertex: Vec3,
    bone_transforms: &[DualQuat],
    bone_indices: &[usize],
    bone_weights: &[f32],
) -> Vec3 {
    if bone_indices.is_empty() || bone_weights.is_empty() {
        return vertex;
    }

    let mut dual_quats = Vec::new();
    let mut weights = Vec::new();

    for i in 0..bone_indices.len().min(bone_weights.len()) {
        let bone_index = bone_indices[i];
        if bone_index < bone_transforms.len() {
            dual_quats.push(bone_transforms[bone_index]);
            weights.push(bone_weights[i]);
        }
    }

    let blended = DualQuat::blend(&dual_quats, &weights);
    blended.transform_point(vertex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let dq = DualQuat::identity();
        let point = Vec3::new(1.0, 2.0, 3.0);
        let transformed = dq.transform_point(point);

        assert!((transformed.x - point.x).abs() < 1e-5);
        assert!((transformed.y - point.y).abs() < 1e-5);
        assert!((transformed.z - point.z).abs() < 1e-5);
    }

    #[test]
    fn test_translation() {
        let translation = Vec3::new(1.0, 2.0, 3.0);
        let dq = DualQuat::from_translation(translation);

        let extracted = dq.translation();
        assert!((extracted.x - translation.x).abs() < 1e-5);
        assert!((extracted.y - translation.y).abs() < 1e-5);
        assert!((extracted.z - translation.z).abs() < 1e-5);
    }

    #[test]
    fn test_rotation_translation() {
        let rotation = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), 90.0_f32.to_radians());
        let translation = Vec3::new(1.0, 0.0, 0.0);

        let dq = DualQuat::from_rotation_translation(rotation, translation);

        let point = Vec3::new(1.0, 0.0, 0.0);
        let transformed = dq.transform_point(point);

        // 旋转 90° 后再平移
        assert!((transformed.x - 1.0).abs() < 1e-5);
        assert!((transformed.y - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_blend() {
        let dq1 = DualQuat::from_translation(Vec3::new(0.0, 0.0, 0.0));
        let dq2 = DualQuat::from_translation(Vec3::new(2.0, 0.0, 0.0));

        let blended = DualQuat::blend(&[dq1, dq2], &[0.5, 0.5]);

        let translation = blended.translation();
        assert!((translation.x - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_slerp() {
        let dq1 = DualQuat::from_translation(Vec3::new(0.0, 0.0, 0.0));
        let dq2 = DualQuat::from_translation(Vec3::new(2.0, 0.0, 0.0));

        let interpolated = dq1.slerp(&dq2, 0.5);

        let translation = interpolated.translation();
        assert!((translation.x - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_inverse() {
        let translation = Vec3::new(1.0, 2.0, 3.0);
        let dq = DualQuat::from_translation(translation);
        let inv = dq.inverse();

        let point = Vec3::new(5.0, 5.0, 5.0);
        let transformed = dq.transform_point(point);
        let back = inv.transform_point(transformed);

        assert!((back.x - point.x).abs() < 1e-4);
        assert!((back.y - point.y).abs() < 1e-4);
        assert!((back.z - point.z).abs() < 1e-4);
    }

    #[test]
    fn test_skin_vertex() {
        let bone1 = DualQuat::from_translation(Vec3::new(1.0, 0.0, 0.0));
        let bone2 = DualQuat::from_translation(Vec3::new(0.0, 1.0, 0.0));

        let vertex = Vec3::new(0.0, 0.0, 0.0);
        let bone_transforms = vec![bone1, bone2];
        let bone_indices = vec![0, 1];
        let bone_weights = vec![0.5, 0.5];

        let skinned = skin_vertex(vertex, &bone_transforms, &bone_indices, &bone_weights);

        assert!((skinned.x - 0.5).abs() < 1e-4);
        assert!((skinned.y - 0.5).abs() < 1e-4);
    }
}
