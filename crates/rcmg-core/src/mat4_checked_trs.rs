//! 固定维仿射矩阵的有界 TRS 分解；不持有领域状态或自行选择容差策略。

use crate::{FloatScalar, Mat3, Mat4, Quat, SignedScalar, XYZ};
use core::ops::Neg;

/// TRS 分解结果按缩放、单位旋转、平移排列；复用现有数值类型，不分配或包装数据。
pub type ScaleRotationTranslation<T> = (XYZ<T>, Quat<T>, XYZ<T>);

/// 仿射矩阵不能可靠地表示为平移、单位旋转与对角缩放的原因。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrsDecompositionError {
    /// 相对容差必须有限，且位于 `[0, 1)`。
    InvalidTolerance,
    /// 输入矩阵含有 NaN 或无穷大。
    NonFinite,
    /// 齐次矩阵的最后一行不严格等于 `[0, 0, 0, 1]`。
    NonAffine,
    /// 线性部分存在零轴或线性相关轴。
    Singular,
    /// 归一化轴不正交，剪切超过调用者给定的相对容差。
    Shear,
    /// 缩放溢出，或输出 TRS 不能在给定相对界内还原输入。
    Unrepresentable,
}

impl core::fmt::Display for TrsDecompositionError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTolerance => "TRS 分解相对容差必须有限且位于 [0, 1)",
            Self::NonFinite => "TRS 分解矩阵含非有限数值",
            Self::NonAffine => "TRS 分解要求严格仿射矩阵",
            Self::Singular => "TRS 分解矩阵的线性部分奇异",
            Self::Shear => "矩阵剪切超过 TRS 分解相对容差",
            Self::Unrepresentable => "TRS 无法在指定相对容差内还原矩阵",
        })
    }
}

impl core::error::Error for TrsDecompositionError {}

impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Mat4<T> {
    /// 检查并分解仿射矩阵，返回 `(scale, rotation, translation)`。
    ///
    /// `relative_tolerance` 为调用者提供的无量纲界，适用于归一化轴的
    /// 点积，以及每列相对于该列最大绝对分量的重构误差；不使用全矩阵
    /// 最大值，避免大平移或大尺度掩盖小轴上的错误。`f32` 通常可从
    /// `1e-5` 开始，最终容差由调用域的精度要求决定。
    ///
    /// 输入必须有限，最后一行严格为 `[0, 0, 0, 1]`，且三个轴非零、
    /// 线性无关。支持正交的非均匀缩放；超界剪切显式失败，不作近似
    /// 正交化。镜像时固定把负号放到 X 缩放，因而不承诺恢复原始各轴
    /// 符号，但承诺重构矩阵在上述误差界内等价。旋转返回单位四元数。
    ///
    /// 固定大小、无分配；借用输入，不修改矩阵。兼容 `no_std + libm`。
    pub fn try_to_scale_rotation_translation(
        &self,
        relative_tolerance: T,
    ) -> Result<ScaleRotationTranslation<T>, TrsDecompositionError> {
        use TrsDecompositionError as Error;
        if !finite(relative_tolerance)
            || relative_tolerance < T::ZERO
            || relative_tolerance >= T::ONE
        {
            return Err(Error::InvalidTolerance);
        }
        let columns = [self.x_axis, self.y_axis, self.z_axis, self.w_axis];
        if columns
            .iter()
            .any(|column| column.to_array().into_iter().any(|v| !finite(v)))
        {
            return Err(Error::NonFinite);
        }
        if self.x_axis.w != T::ZERO
            || self.y_axis.w != T::ZERO
            || self.z_axis.w != T::ZERO
            || self.w_axis.w != T::ONE
        {
            return Err(Error::NonAffine);
        }
        let source = [
            XYZ::new(self.x_axis.x, self.x_axis.y, self.x_axis.z),
            XYZ::new(self.y_axis.x, self.y_axis.y, self.y_axis.z),
            XYZ::new(self.z_axis.x, self.z_axis.y, self.z_axis.z),
        ];
        let (mut x_axis, mut x_scale) = normalize_axis(source[0])?;
        let (y_axis, y_scale) = normalize_axis(source[1])?;
        let (z_axis, z_scale) = normalize_axis(source[2])?;
        let handedness = x_axis.dot(y_axis.cross(z_axis));
        if handedness == T::ZERO {
            return Err(Error::Singular);
        }
        if [x_axis.dot(y_axis), x_axis.dot(z_axis), y_axis.dot(z_axis)]
            .into_iter()
            .any(|dot| dot.abs() > relative_tolerance)
        {
            return Err(Error::Shear);
        }
        // TRS 的符号分配并不唯一；固定 X 轴承担镜像，保持旋转为正定向。
        if handedness < T::ZERO {
            x_axis = -x_axis;
            x_scale = -x_scale;
        }
        let rotation = Quat::from_mat3(Mat3::from_cols(x_axis, y_axis, z_axis)).normalize();
        if rotation
            .to_xyzw()
            .to_array()
            .into_iter()
            .any(|value| !finite(value))
        {
            return Err(Error::Unrepresentable);
        }
        let reconstructed = rotation.to_mat3();
        for (axis, scale, original) in [
            (reconstructed.x_axis, x_scale, source[0]),
            (reconstructed.y_axis, y_scale, source[1]),
            (reconstructed.z_axis, z_scale, source[2]),
        ] {
            check_reconstruction(axis, scale, original, relative_tolerance)?;
        }
        Ok((
            XYZ::new(x_scale, y_scale, z_scale),
            rotation,
            XYZ::new(self.w_axis.x, self.w_axis.y, self.w_axis.z),
        ))
    }
}

// IEEE 浮点的有限数乘零为零，NaN/无穷乘零为 NaN；不增加第二标量 trait。
pub(crate) fn finite<T: FloatScalar>(value: T) -> bool {
    value * T::ZERO == T::ZERO
}

fn largest<T: FloatScalar>(axis: XYZ<T>) -> T {
    axis.x.abs().max(axis.y.abs()).max(axis.z.abs())
}

fn normalize_axis<T: FloatScalar>(axis: XYZ<T>) -> Result<(XYZ<T>, T), TrsDecompositionError> {
    let maximum = largest(axis);
    if maximum == T::ZERO {
        return Err(TrsDecompositionError::Singular);
    }
    // 先缩至 [-1,1]，避免长度平方溢出/下溢；逐分量除法避免倒数溢出。
    let scaled = XYZ::new(axis.x / maximum, axis.y / maximum, axis.z / maximum);
    let length = scaled.dot(scaled).sqrt();
    let scale = maximum * length;
    if !finite(scale) {
        return Err(TrsDecompositionError::Unrepresentable);
    }
    Ok((
        XYZ::new(scaled.x / length, scaled.y / length, scaled.z / length),
        scale,
    ))
}

fn check_reconstruction<T: FloatScalar>(
    rotation_axis: XYZ<T>,
    scale: T,
    original: XYZ<T>,
    tolerance: T,
) -> Result<(), TrsDecompositionError> {
    let maximum = largest(original);
    let relative_scale = scale / maximum;
    for (rotated, source) in [
        (rotation_axis.x, original.x),
        (rotation_axis.y, original.y),
        (rotation_axis.z, original.z),
    ] {
        // 在缩放回极小数前比较，防止下溢舍入把不可还原的 TRS 伪装成相等。
        let error = (rotated * relative_scale - source / maximum).abs();
        if !finite(rotated * scale) || !finite(error) || error > tolerance {
            return Err(TrsDecompositionError::Unrepresentable);
        }
    }
    Ok(())
}
