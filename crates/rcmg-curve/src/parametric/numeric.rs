//! 原精度合同选择；不额外创建标量类型、向量或计算后端。
use rcmg_core::{FloatScalar, XYZ};

/// f32作者保持原求值舍入；f64复用Core缩放范数，避免中间平方溢出/下溢。
pub(super) fn length<T: FloatScalar>(value: XYZ<T>) -> T {
    if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS {
        value.length()
    } else {
        rcmg_core::reduction::norm([value.x, value.y, value.z].into_iter())
    }
}

/// 原f32求值器的分母保护保持；f64使用真实非零分母，不截断几何/权重尺度。
pub(super) fn denominator<T: FloatScalar>(value: T, original_floor: f64) -> T {
    if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS {
        value.max(T::from_f64(original_floor))
    } else {
        value
    }
}
