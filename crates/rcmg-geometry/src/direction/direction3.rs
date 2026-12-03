//! Direction3 的原类型与实现。

use rcmg_core::{FloatScalar, XYZ};

/// 3D 单位方向向量
///
/// 保证始终归一化（长度为 1）的 3D 向量。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Direction3;
/// use rcmg_core::XYZ;
///
/// // 创建方向向量（自动归一化）
/// let dir = Direction3::new(1.0_f32, 2.0, 2.0);
/// assert!((dir.as_vec().length() - 1.0_f32).abs() < 1e-6_f32);
///
/// // 从向量创建
/// let vec = XYZ::new(1.0_f32, 0.0, 0.0);
/// let dir = Direction3::from_vec(vec);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Direction3<T: FloatScalar = f32> {
    inner: XYZ<T>,
}

impl<T: FloatScalar> Direction3<T> {
    /// 创建新的方向向量（自动归一化）
    ///
    /// # Panics
    ///
    /// 如果输入向量长度为零，则会 panic。
    #[inline]
    pub fn new(x: T, y: T, z: T) -> Self {
        let vec = XYZ::new(x, y, z);
        Self::from_vec(vec)
    }

    /// 从向量创建方向（自动归一化）
    ///
    /// # Panics
    ///
    /// 如果输入向量长度为零，则会 panic。
    #[inline]
    pub fn from_vec(v: XYZ<T>) -> Self {
        let normalized = v.normalize();
        Self { inner: normalized }
    }

    /// 尝试从向量创建方向（如果长度为零则返回 None）
    #[inline]
    pub fn try_from_vec(v: XYZ<T>) -> Option<Self> {
        let len = v.length();
        let epsilon = T::from_f32(1e-10);
        if len > epsilon {
            Some(Self { inner: v / len })
        } else {
            None
        }
    }

    /// 创建 X 轴方向
    #[inline]
    pub fn x_axis() -> Self {
        Self {
            inner: XYZ::new(T::ONE, T::ZERO, T::ZERO),
        }
    }

    /// 创建 Y 轴方向
    #[inline]
    pub fn y_axis() -> Self {
        Self {
            inner: XYZ::new(T::ZERO, T::ONE, T::ZERO),
        }
    }

    /// 创建 Z 轴方向
    #[inline]
    pub fn z_axis() -> Self {
        Self {
            inner: XYZ::new(T::ZERO, T::ZERO, T::ONE),
        }
    }

    /// 获取 X 分量
    #[inline]
    pub fn x(&self) -> T {
        self.inner.x
    }

    /// 获取 Y 分量
    #[inline]
    pub fn y(&self) -> T {
        self.inner.y
    }

    /// 获取 Z 分量
    #[inline]
    pub fn z(&self) -> T {
        self.inner.z
    }

    /// 获取内部向量
    #[inline]
    pub fn as_vec(&self) -> XYZ<T> {
        self.inner
    }

    /// 计算与另一个方向的点积
    #[inline]
    pub fn dot(&self, other: &Self) -> T {
        self.inner.dot(other.inner)
    }

    /// 计算与另一个方向的叉积
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Direction3;
    ///
    /// let dir1 = Direction3::<f32>::x_axis();
    /// let dir2 = Direction3::<f32>::y_axis();
    /// let cross = dir1.cross(&dir2);
    /// assert!((cross.z() - 1.0).abs() < 1e-6);
    /// ```
    #[inline]
    pub fn cross(&self, other: &Self) -> Self {
        Self {
            inner: self.inner.cross(other.inner).normalize(),
        }
    }

    /// 计算与另一个方向的夹角（弧度）
    #[inline]
    pub fn angle(&self, other: &Self) -> T {
        let dot = self.dot(other).clamp(T::from_f32(-1.0), T::ONE);
        dot.acos()
    }

    /// 判断是否与另一个方向平行
    #[inline]
    pub fn is_parallel(&self, other: &Self, tolerance: T) -> bool {
        let angle = self.angle(other);
        let pi = T::from_f32(core::f32::consts::PI);
        angle < tolerance || (pi - angle).abs() < tolerance
    }

    /// 判断是否与另一个方向垂直
    #[inline]
    pub fn is_perpendicular(&self, other: &Self, tolerance: T) -> bool {
        let angle = self.angle(other);
        let half_pi = T::from_f32(core::f32::consts::FRAC_PI_2);
        (angle - half_pi).abs() < tolerance
    }

    /// 反转方向
    #[inline]
    pub fn reversed(&self) -> Self {
        Self {
            inner: self.inner * T::from_f32(-1.0),
        }
    }
}
