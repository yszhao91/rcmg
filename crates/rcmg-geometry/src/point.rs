//! 点类型（Point2 和 Point3）

use core::ops::{Add, Sub};
use rcmg_core::{FloatScalar, Scalar, Vec2, Vec3, XY, XYZ};

/// 二维点（表示位置）
///
/// # 语义
///
/// `Point2<T>` 表示二维空间中的**点**（位置），与 `Vec2<T>`（位移）语义不同。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - OCCT: `gp_Pnt2d`
/// - CGAL: `Point_2<K>`
///
/// # 运算符语义
///
/// - `Point2 - Point2 → Vec2` - 两点相减得位移
/// - `Point2 + Vec2 → Point2` - 点沿向量平移
/// - `Point2 - Vec2 → Point2` - 点沿向量反向平移
/// - `Point2 + Point2` - ❌ 编译错误（两个位置相加无意义）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T]  // 8 字节（f32）或 16 字节（f64）
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Point2;
/// use rcmg_core::Vec2;
///
/// let p1 = Point2::new(1.0, 2.0);
/// let p2 = Point2::new(4.0, 6.0);
///
/// // 两点相减得向量
/// let v: Vec2<f32> = p2 - p1;
/// assert_eq!(v.x(), 3.0);
/// assert_eq!(v.y(), 4.0);
///
/// // 点沿向量平移
/// let p3 = p1 + v;
/// assert_eq!(p3.x(), 4.0);
/// assert_eq!(p3.y(), 6.0);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Point2<T = f32> {
    pub(crate) inner: XY<T>,
}

/// 三维点（表示位置）
///
/// # 语义
///
/// `Point3<T>` 表示三维空间中的**点**（位置），与 `Vec3<T>`（位移）语义不同。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - OCCT: `gp_Pnt`
/// - CGAL: `Point_3<K>`
///
/// # 运算符语义
///
/// - `Point3 - Point3 → Vec3` - 两点相减得位移
/// - `Point3 + Vec3 → Point3` - 点沿向量平移
/// - `Point3 - Vec3 → Point3` - 点沿向量反向平移
/// - `Point3 + Point3` - ❌ 编译错误（两个位置相加无意义）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T, z: T]  // 12 字节（f32）或 24 字节（f64）
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Point3;
/// use rcmg_core::Vec3;
///
/// let p1 = Point3::new(1.0, 2.0, 3.0);
/// let p2 = Point3::new(4.0, 6.0, 9.0);
///
/// // 两点相减得向量
/// let v: Vec3<f32> = p2 - p1;
/// assert_eq!(v.x(), 3.0);
/// assert_eq!(v.y(), 4.0);
/// assert_eq!(v.z(), 6.0);
///
/// // 点沿向量平移
/// let p3 = p1 + v;
/// assert_eq!(p3.x(), 4.0);
/// assert_eq!(p3.y(), 6.0);
/// assert_eq!(p3.z(), 9.0);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Point3<T = f32> {
    pub(crate) inner: XYZ<T>,
}

mod planar;
mod spatial;
#[cfg(test)]
mod tests;
