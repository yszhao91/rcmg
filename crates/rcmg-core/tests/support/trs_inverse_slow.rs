//! 兼容性专用旧慢路快照；不是数学正确性oracle或第二生产Owner。
use core::ops::Neg;
use rcmg_core::{FloatScalar, Mat4, SignedScalar, TrsDecompositionError, XYZ, XYZW};

fn finite<T: FloatScalar>(value: T) -> bool {
    value * T::ZERO == T::ZERO
}

pub fn inverse<T>(matrix: &Mat4<T>, tolerance: T) -> Result<Mat4<T>, TrsDecompositionError>
where
    T: FloatScalar + SignedScalar + Neg<Output = T>,
{
    let (scale, rotation, translation) = matrix.try_to_scale_rotation_translation(tolerance)?;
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
    let result = Mat4::from_cols(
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
