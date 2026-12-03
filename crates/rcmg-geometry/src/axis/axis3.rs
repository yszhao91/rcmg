//! Axis 的原类型与实现。

use rcmg_core::{FloatScalar, XYZ};

/// 三维空间中的轴
///
/// 由一个位置点（location）和一个方向向量（direction）定义。
/// 方向向量通常是归一化的单位向量。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Axis;
/// use rcmg_core::XYZ;
///
/// // 创建 Z 轴
/// let z_axis = Axis::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
///
/// // 获取轴上的点
/// let point = z_axis.point_at(5.0);
/// assert_eq!(point, XYZ::new(0.0, 0.0, 5.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Axis<T: FloatScalar = f32> {
    /// 轴上的位置点（通常是原点或起点）
    pub location: XYZ<T>,

    /// 轴的方向（单位向量）
    pub direction: XYZ<T>,
}

impl<T: FloatScalar> Axis<T> {
    /// 创建新的轴
    ///
    /// # 参数
    ///
    /// - `location` - 轴上的位置点
    /// - `direction` - 轴的方向向量（会自动归一化）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Axis;
    /// use rcmg_core::XYZ;
    ///
    /// let axis = Axis::new(XYZ::new(1.0, 2.0, 3.0), XYZ::new(0.0, 1.0, 0.0));
    /// ```
    #[inline]
    pub fn new(location: XYZ<T>, direction: XYZ<T>) -> Self {
        Self {
            location,
            direction: direction.normalize(),
        }
    }

    /// 创建标准 X 轴（原点，X 方向）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Axis;
    /// use rcmg_core::XYZ;
    ///
    /// let x_axis = Axis::<f32>::x_axis();
    /// assert_eq!(x_axis.location, XYZ::new(0.0, 0.0, 0.0));
    /// assert_eq!(x_axis.direction, XYZ::new(1.0, 0.0, 0.0));
    /// ```
    #[inline]
    pub fn x_axis() -> Self {
        Self {
            location: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            direction: XYZ::new(T::ONE, T::ZERO, T::ZERO),
        }
    }

    /// 创建标准 Y 轴（原点，Y 方向）
    #[inline]
    pub fn y_axis() -> Self {
        Self {
            location: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            direction: XYZ::new(T::ZERO, T::ONE, T::ZERO),
        }
    }

    /// 创建标准 Z 轴（原点，Z 方向）
    #[inline]
    pub fn z_axis() -> Self {
        Self {
            location: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            direction: XYZ::new(T::ZERO, T::ZERO, T::ONE),
        }
    }

    /// 获取轴上距离位置点 t 单位的点
    ///
    /// # 参数
    ///
    /// - `t` - 沿轴方向的距离（可以是负数）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Axis;
    /// use rcmg_core::XYZ;
    ///
    /// let axis = Axis::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    /// let point = axis.point_at(5.0);
    /// assert_eq!(point, XYZ::new(5.0, 0.0, 0.0));
    /// ```
    #[inline]
    pub fn point_at(&self, t: T) -> XYZ<T> {
        self.location + self.direction * t
    }

    /// 计算点到轴的距离
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Axis;
    /// use rcmg_core::XYZ;
    ///
    /// let axis = Axis::z_axis();
    /// let point = XYZ::new(3.0_f32, 4.0, 10.0);
    /// let distance = axis.distance_to_point(point);
    /// assert!((distance - 5.0_f32).abs() < 1e-6_f32);
    /// ```
    #[inline]
    pub fn distance_to_point(&self, point: XYZ<T>) -> T {
        let v = point - self.location;
        let projection = v.dot(self.direction);
        let projected_point = self.location + self.direction * projection;
        (point - projected_point).length()
    }

    /// 将点投影到轴上
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Axis;
    /// use rcmg_core::XYZ;
    ///
    /// let axis = Axis::z_axis();
    /// let point = XYZ::new(3.0, 4.0, 10.0);
    /// let projected = axis.project_point(point);
    /// assert_eq!(projected, XYZ::new(0.0, 0.0, 10.0));
    /// ```
    #[inline]
    pub fn project_point(&self, point: XYZ<T>) -> XYZ<T> {
        let v = point - self.location;
        let t = v.dot(self.direction);
        self.point_at(t)
    }

    /// 反转轴的方向
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Axis;
    /// use rcmg_core::XYZ;
    ///
    /// let axis = Axis::x_axis();
    /// let reversed = axis.reversed();
    /// assert_eq!(reversed.direction, XYZ::new(-1.0, 0.0, 0.0));
    /// ```
    #[inline]
    pub fn reversed(&self) -> Self {
        Self {
            location: self.location,
            direction: self.direction * T::from_f32(-1.0),
        }
    }

    /// 平移轴
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Axis;
    /// use rcmg_core::XYZ;
    ///
    /// let axis = Axis::x_axis();
    /// let translated = axis.translated(XYZ::new(0.0, 0.0, 5.0));
    /// assert_eq!(translated.location, XYZ::new(0.0, 0.0, 5.0));
    /// ```
    #[inline]
    pub fn translated(&self, offset: XYZ<T>) -> Self {
        Self {
            location: self.location + offset,
            direction: self.direction,
        }
    }
}
