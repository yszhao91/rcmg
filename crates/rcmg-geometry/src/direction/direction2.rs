//! Direction2 的原类型与实现。

use rcmg_core::{FloatScalar, XY};

/// 2D 单位方向向量
///
/// 保证始终归一化（长度为 1）的 2D 向量。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Direction2;
/// use rcmg_core::XY;
///
/// // 创建方向向量（自动归一化）
/// let dir = Direction2::new(3.0_f32, 4.0);
/// assert!((dir.as_vec().length() - 1.0_f32).abs() < 1e-6_f32);
///
/// // 从向量创建
/// let vec = XY::new(1.0_f32, 1.0);
/// let dir = Direction2::from_vec(vec);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Direction2<T: FloatScalar = f32> {
    inner: XY<T>,
}

impl<T: FloatScalar> Direction2<T> {
    /// 创建新的方向向量（自动归一化）
    ///
    /// # 参数
    ///
    /// - `x` - X 分量
    /// - `y` - Y 分量
    ///
    /// # Panics
    ///
    /// 如果输入向量长度为零，则会 panic。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Direction2;
    ///
    /// let dir = Direction2::new(3.0_f32, 4.0);
    /// assert!((dir.x() - 0.6_f32).abs() < 1e-6_f32);
    /// assert!((dir.y() - 0.8_f32).abs() < 1e-6_f32);
    /// ```
    #[inline]
    pub fn new(x: T, y: T) -> Self {
        let vec = XY::new(x, y);
        Self::from_vec(vec)
    }

    /// 从向量创建方向（自动归一化）
    ///
    /// # Panics
    ///
    /// 如果输入向量长度为零，则会 panic。
    #[inline]
    pub fn from_vec(v: XY<T>) -> Self {
        let normalized = v.normalize();
        Self { inner: normalized }
    }

    /// 尝试从向量创建方向（如果长度为零则返回 None）
    #[inline]
    pub fn try_from_vec(v: XY<T>) -> Option<Self> {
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
            inner: XY::new(T::ONE, T::ZERO),
        }
    }

    /// 创建 Y 轴方向
    #[inline]
    pub fn y_axis() -> Self {
        Self {
            inner: XY::new(T::ZERO, T::ONE),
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

    /// 获取内部向量
    #[inline]
    pub fn as_vec(&self) -> XY<T> {
        self.inner
    }

    /// 计算与另一个方向的点积
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Direction2;
    ///
    /// let dir1 = Direction2::<f32>::x_axis();
    /// let dir2 = Direction2::<f32>::y_axis();
    /// assert!((dir1.dot(&dir2)).abs() < 1e-6_f32);
    /// ```
    #[inline]
    pub fn dot(&self, other: &Self) -> T {
        self.inner.dot(other.inner)
    }

    /// 计算与另一个方向的夹角（弧度）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Direction2;
    /// use std::f32::consts::PI;
    ///
    /// let dir1 = Direction2::<f32>::x_axis();
    /// let dir2 = Direction2::<f32>::y_axis();
    /// let angle = dir1.angle(&dir2);
    /// assert!((angle - PI / 2.0).abs() < 1e-6);
    /// ```
    #[inline]
    pub fn angle(&self, other: &Self) -> T {
        let dot = self.dot(other).clamp(T::from_f32(-1.0), T::ONE);
        dot.acos()
    }

    /// 判断是否与另一个方向平行
    ///
    /// # 参数
    ///
    /// - `other` - 另一个方向
    /// - `tolerance` - 容差（弧度）
    #[inline]
    pub fn is_parallel(&self, other: &Self, tolerance: T) -> bool {
        let angle = self.angle(other);
        let pi = T::from_f32(core::f32::consts::PI);
        angle < tolerance || (pi - angle).abs() < tolerance
    }

    /// 判断是否与另一个方向垂直
    ///
    /// # 参数
    ///
    /// - `other` - 另一个方向
    /// - `tolerance` - 容差（弧度）
    #[inline]
    pub fn is_perpendicular(&self, other: &Self, tolerance: T) -> bool {
        let angle = self.angle(other);
        let half_pi = T::from_f32(core::f32::consts::FRAC_PI_2);
        (angle - half_pi).abs() < tolerance
    }

    /// 旋转方向（逆时针）
    ///
    /// # 参数
    ///
    /// - `angle` - 旋转角度（弧度）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Direction2;
    /// use std::f32::consts::PI;
    ///
    /// let dir = Direction2::x_axis();
    /// let rotated = dir.rotate(PI / 2.0);
    /// assert!((rotated.x()).abs() < 1e-6);
    /// assert!((rotated.y() - 1.0).abs() < 1e-6);
    /// ```
    #[inline]
    pub fn rotate(&self, angle: T) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        let x = self.inner.x * cos - self.inner.y * sin;
        let y = self.inner.x * sin + self.inner.y * cos;
        Self {
            inner: XY::new(x, y),
        }
    }

    /// 获取垂直方向（逆时针旋转 90 度）
    #[inline]
    pub fn perpendicular(&self) -> Self {
        Self {
            inner: XY::new(T::from_f32(-1.0) * self.inner.y, self.inner.x),
        }
    }

    /// 反转方向
    #[inline]
    pub fn reversed(&self) -> Self {
        Self {
            inner: self.inner * T::from_f32(-1.0),
        }
    }
}
