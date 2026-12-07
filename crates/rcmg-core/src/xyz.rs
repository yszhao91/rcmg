//! 三维坐标（泛型纯数据）

/// 三维坐标（泛型纯数据，无语义）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T, z: T]
/// ```
///
/// # 用途
///
/// - 存储三维坐标数据
/// - 作为 Vec3/Point3/Dir3 的底层数据
/// - 对具有相应布局合同的T用于C/GPU边界；梯度标量不能直接上传GPU
///
/// # 无语义约束
///
/// `XYZ<T>` 是纯数据类型，不区分点、向量、方向。
/// 语义由上层类型提供（rcmg-game 的 Vec3，rcmg-geometry 的 Point3/Dir3）。
///
/// # 类型参数
///
/// - `T`: 原始标量；构造不要求Copy，基础代数按实际所需标准运算约束
/// - 默认为 `f32`（游戏引擎常用）
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
///
/// // 默认 f32
/// let a = XYZ::new(1.0, 2.0, 3.0);
/// let b = XYZ::new(4.0, 5.0, 6.0);
/// let dot = a.dot(b);
///
/// // 显式 f64
/// let c = XYZ::<f64>::new(1.0, 2.0, 3.0);
///
/// // 整数
/// let d = XYZ::<i32>::new(1, 2, 3);
/// ```
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct XYZ<T = f32> {
    /// X 坐标
    pub x: T,
    /// Y 坐标
    pub y: T,
    /// Z 坐标
    pub z: T,
}

mod access;
mod algebra;
mod assignment;
mod construction;
mod floating;
mod operators;
mod scalar;
#[cfg(test)]
mod tests;
