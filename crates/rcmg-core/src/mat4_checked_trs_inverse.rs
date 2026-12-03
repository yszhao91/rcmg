//! 对已检查的 TRS 构造仿射逆矩阵，不计算易溢出的四阶行列式。

use crate::mat4_checked_trs::finite;
use crate::{
    FloatScalar, Mat3, Mat4, Quat, ScaleRotationTranslation, SignedScalar, TrsDecompositionError,
    XYZ, XYZW,
};
use core::ops::Neg;

impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Mat4<T> {
    /// 仅对可按指定相对界分解的 TRS 输入，检查并返回一般仿射逆矩阵。
    ///
    /// 复用 [`Self::try_to_scale_rotation_translation`] 的输入和容差合同，
    /// 按 `S⁻¹ * Rᵀ * T⁻¹` 构造。逆矩阵可以不是可分解的 TRS；
    /// 不调用旧的无检查四阶逆，也不在失败时回退身份矩阵。
    /// 各逆矩阵元素必须有限，否则返回 `Unrepresentable`。
    /// 固定大小、无分配，只读输入。
    pub fn try_inverse_trs(&self, relative_tolerance: T) -> Result<Self, TrsDecompositionError> {
        let (scale, rotation, translation) =
            match exact_identity_linear_factors(self, relative_tolerance) {
                Some(factors) => factors,
                None => self.try_to_scale_rotation_translation(relative_tolerance)?,
            };
        let rotation = rotation.to_mat3();
        let row_x = XYZ::new(
            rotation.x_axis.x / scale.x,
            rotation.x_axis.y / scale.x,
            rotation.x_axis.z / scale.x,
        );
        let row_y = XYZ::new(
            rotation.y_axis.x / scale.y,
            rotation.y_axis.y / scale.y,
            rotation.y_axis.z / scale.y,
        );
        let row_z = XYZ::new(
            rotation.z_axis.x / scale.z,
            rotation.z_axis.y / scale.z,
            rotation.z_axis.z / scale.z,
        );
        let inverse_translation = XYZ::new(
            inverse_translation(rotation.x_axis, translation, scale.x),
            inverse_translation(rotation.y_axis, translation, scale.y),
            inverse_translation(rotation.z_axis, translation, scale.z),
        );
        let result = Self::from_cols(
            XYZW::new(row_x.x, row_y.x, row_z.x, T::ZERO),
            XYZW::new(row_x.y, row_y.y, row_z.y, T::ZERO),
            XYZW::new(row_x.z, row_y.z, row_z.z, T::ZERO),
            XYZW::new(
                inverse_translation.x,
                inverse_translation.y,
                inverse_translation.z,
                T::ONE,
            ),
        );
        if [result.x_axis, result.y_axis, result.z_axis, result.w_axis]
            .into_iter()
            .any(|axis| axis.to_array().into_iter().any(|v| !finite(v)))
        {
            return Err(TrsDecompositionError::Unrepresentable);
        }
        Ok(result)
    }
}

// 仅严格单位线性矩阵获得此证书；失败全部回原分解，保原错误优先级。
// 不用近似单位判断，也不要求调用者/场景/样本标志。
fn exact_identity_linear_factors<T>(
    matrix: &Mat4<T>,
    tolerance: T,
) -> Option<ScaleRotationTranslation<T>>
where
    T: FloatScalar + SignedScalar + Neg<Output = T>,
{
    if !finite(tolerance)
        || tolerance < T::ZERO
        || tolerance >= T::ONE
        || matrix.x_axis != XYZW::new(T::ONE, T::ZERO, T::ZERO, T::ZERO)
        || matrix.y_axis != XYZW::new(T::ZERO, T::ONE, T::ZERO, T::ZERO)
        || matrix.z_axis != XYZW::new(T::ZERO, T::ZERO, T::ONE, T::ZERO)
        || matrix.w_axis.w != T::ONE
        || matrix.w_axis.to_array().into_iter().any(|v| !finite(v))
    {
        return None;
    }
    // 原normalize_axis对严格单位轴只除以1，连符号零也保持。
    // 因而借原轴走同一Quat转换/归一化，不能以常量I替换后改变零位。
    let axes = Mat3::from_cols(
        XYZ::new(matrix.x_axis.x, matrix.x_axis.y, matrix.x_axis.z),
        XYZ::new(matrix.y_axis.x, matrix.y_axis.y, matrix.y_axis.z),
        XYZ::new(matrix.z_axis.x, matrix.z_axis.y, matrix.z_axis.z),
    );
    Some((
        XYZ::new(T::ONE, T::ONE, T::ONE),
        Quat::from_mat3(axes).normalize(),
        XYZ::new(matrix.w_axis.x, matrix.w_axis.y, matrix.w_axis.z),
    ))
}

fn inverse_translation<T: FloatScalar + Neg<Output = T>>(
    axis: XYZ<T>,
    translation: XYZ<T>,
    scale: T,
) -> T {
    let maximum = translation
        .x
        .abs()
        .max(translation.y.abs())
        .max(translation.z.abs());
    if maximum == T::ZERO {
        return T::ZERO;
    }
    // 平移先缩放，再作旋转投影，避免三个大坐标的点积先溢出。
    let projected = axis.dot(XYZ::new(
        translation.x / maximum,
        translation.y / maximum,
        translation.z / maximum,
    ));
    if projected == T::ZERO {
        return T::ZERO;
    }
    let ratio = maximum / scale;
    if !finite(ratio) || ratio == T::ZERO {
        // 比值自身不可表示时先乘投影；使最终可表示的小投影不被提前拒绝。
        -(maximum * projected) / scale
    } else {
        -(ratio * projected)
    }
}

#[cfg(test)]
mod tests;
