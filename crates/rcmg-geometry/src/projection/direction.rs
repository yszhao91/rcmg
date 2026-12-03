//! 最近点计算中的方向退化处理；不以固定长度阈值吞掉非零方向。
use rcmg_core::{FloatScalar, XYZ};

/// 固定三维向量的缩放范数，避免平方中间溢出或下溢。
pub(crate) fn scaled_length<T: FloatScalar>(value: XYZ<T>) -> T {
    rcmg_core::reduction::norm([value.x, value.y, value.z].into_iter())
}

/// 在可表示差向量域内归一化；仅精确零向量使用调用方给定的非唯一方向。
pub(crate) fn unit_or<T: FloatScalar>(value: XYZ<T>, fallback: XYZ<T>) -> XYZ<T> {
    let scale = value.x.abs().max(value.y.abs()).max(value.z.abs());
    if scale == T::ZERO {
        fallback
    } else {
        let scaled = value / scale;
        scaled / scaled.length()
    }
}

/// 返回任意轴的一个单位径向；零轴表示球退化，此时任选 X 方向。
pub(crate) fn radial_direction<T: FloatScalar>(axis: XYZ<T>) -> XYZ<T> {
    let x = XYZ::new(T::ONE, T::ZERO, T::ZERO);
    let axis = unit_or(axis, XYZ::ZERO);
    if axis == XYZ::ZERO {
        return x;
    }
    let basis = if axis.x.abs() <= axis.y.abs() && axis.x.abs() <= axis.z.abs() {
        x
    } else if axis.y.abs() <= axis.z.abs() {
        XYZ::new(T::ZERO, T::ONE, T::ZERO)
    } else {
        XYZ::new(T::ZERO, T::ZERO, T::ONE)
    };
    unit_or(axis.cross(basis), x)
}

/// f32 坐标先精确扩宽再计算差，避免短边平方下溢及大坐标差溢出。
pub(crate) fn wide(value: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(value.x), f64::from(value.y), f64::from(value.z))
}

pub(crate) fn narrow(value: XYZ<f64>) -> XYZ<f32> {
    XYZ::new(value.x as f32, value.y as f32, value.z as f32)
}
