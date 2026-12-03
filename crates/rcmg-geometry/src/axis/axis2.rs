//! Axis2 的原类型与实现。

use rcmg_core::{FloatScalar, XY};

/// 二维空间中的轴
///
/// 由一个位置点（origin）和一个方向向量（direction）定义。
/// 方向向量通常是归一化的单位向量。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Axis2;
/// use rcmg_core::XY;
///
/// // 创建 X 轴
/// let x_axis = Axis2::new(XY::new(0.0_f32, 0.0), XY::new(1.0, 0.0));
///
/// // 获取轴上的点
/// let point = x_axis.point_at(5.0);
/// assert_eq!(point, XY::new(5.0, 0.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Axis2<T: FloatScalar = f32> {
    /// 轴上的位置点（通常是原点或起点）
    pub origin: XY<T>,

    /// 轴的方向（单位向量）
    pub direction: XY<T>,
}

impl<T: FloatScalar> Axis2<T> {
    /// 创建新的轴
    ///
    /// # 参数
    ///
    /// - `origin` - 轴上的位置点
    /// - `direction` - 轴的方向向量（会自动归一化）
    #[inline]
    pub fn new(origin: XY<T>, direction: XY<T>) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }

    /// 从两点创建轴
    ///
    /// # 参数
    ///
    /// - `p1` - 起点
    /// - `p2` - 终点
    #[inline]
    pub fn from_points(p1: XY<T>, p2: XY<T>) -> Self {
        Self::new(p1, p2 - p1)
    }

    /// 创建标准 X 轴（原点，X 方向）
    #[inline]
    pub fn x_axis() -> Self {
        Self {
            origin: XY::new(T::ZERO, T::ZERO),
            direction: XY::new(T::ONE, T::ZERO),
        }
    }

    /// 创建标准 Y 轴（原点，Y 方向）
    #[inline]
    pub fn y_axis() -> Self {
        Self {
            origin: XY::new(T::ZERO, T::ZERO),
            direction: XY::new(T::ZERO, T::ONE),
        }
    }

    /// 获取轴上距离原点 t 单位的点
    ///
    /// # 参数
    ///
    /// - `t` - 沿轴方向的距离（可以是负数）
    #[inline]
    pub fn point_at(&self, t: T) -> XY<T> {
        self.origin + self.direction * t
    }

    /// 计算点到轴的距离
    #[inline]
    pub fn distance_to_point(&self, point: XY<T>) -> T {
        let v = point - self.origin;
        let projection = v.dot(self.direction);
        let projected_point = self.origin + self.direction * projection;
        (point - projected_point).length()
    }

    /// 将点投影到轴上
    #[inline]
    pub fn project_point(&self, point: XY<T>) -> XY<T> {
        let v = point - self.origin;
        let t = v.dot(self.direction);
        self.point_at(t)
    }

    /// 计算与另一个轴的夹角（弧度）
    #[inline]
    pub fn angle(&self, other: &Self) -> T {
        let dot = self
            .direction
            .dot(other.direction)
            .clamp(T::from_f32(-1.0), T::ONE);
        dot.acos()
    }

    /// 判断是否与另一个轴平行
    #[inline]
    pub fn is_parallel(&self, other: &Self, tolerance: T) -> bool {
        let angle = self.angle(other);
        let pi = T::from_f32(core::f32::consts::PI);
        angle < tolerance || (pi - angle).abs() < tolerance
    }

    /// 判断是否与另一个轴垂直
    #[inline]
    pub fn is_perpendicular(&self, other: &Self, tolerance: T) -> bool {
        let angle = self.angle(other);
        let half_pi = T::from_f32(core::f32::consts::FRAC_PI_2);
        (angle - half_pi).abs() < tolerance
    }

    /// 反转轴的方向
    #[inline]
    pub fn reversed(&self) -> Self {
        Self {
            origin: self.origin,
            direction: self.direction * T::from_f32(-1.0),
        }
    }

    /// 平移轴
    #[inline]
    pub fn translated(&self, offset: XY<T>) -> Self {
        Self {
            origin: self.origin + offset,
            direction: self.direction,
        }
    }
}
