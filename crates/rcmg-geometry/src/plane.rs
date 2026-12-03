//! 平面（Plane）- 位置 + 法线
//!
//! 在 CAD 和工程几何中，平面由一个位置点和一个法线向量定义。

use rcmg_core::{FloatScalar, XYZ};

/// 三维空间中的平面
///
/// 由一个位置点（origin）和一个法线向量（normal）定义。
/// 法线向量通常是归一化的单位向量。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Plane;
/// use rcmg_core::XYZ;
///
/// // 创建 XY 平面（Z=0）
/// let xy_plane = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
///
/// // 计算点到平面的距离
/// let point = XYZ::new(1.0, 2.0, 5.0);
/// let distance = xy_plane.distance_to_point(point);
/// assert_eq!(distance, 5.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Plane<T: FloatScalar = f32> {
    /// 平面上的原点
    pub origin: XYZ<T>,

    /// 平面的法线（单位向量）
    pub normal: XYZ<T>,
}

impl<T: FloatScalar> Plane<T> {
    /// 创建新的平面
    ///
    /// # 参数
    ///
    /// - `origin` - 平面上的一个点
    /// - `normal` - 平面的法线向量（会自动归一化）
    #[inline]
    pub fn new(origin: XYZ<T>, normal: XYZ<T>) -> Self {
        Self {
            origin,
            normal: normal.normalize(),
        }
    }

    /// 从隐式方程 `normal · point + distance = 0` 创建平面。
    #[inline]
    pub fn from_normal_distance(normal: XYZ<T>, distance: T) -> Self {
        let normal = normal.normalize();
        Self {
            origin: normal * (T::from_f32(-1.0) * distance),
            normal,
        }
    }

    /// 从点和法线创建平面（`new` 的别名，向后兼容）
    #[inline]
    pub fn from_point_normal(point: XYZ<T>, normal: XYZ<T>) -> Self {
        Self::new(point, normal)
    }

    /// 从三个点创建平面
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Plane;
    /// use rcmg_core::XYZ;
    ///
    /// let p1 = XYZ::new(0.0, 0.0, 0.0);
    /// let p2 = XYZ::new(1.0, 0.0, 0.0);
    /// let p3 = XYZ::new(0.0, 1.0, 0.0);
    /// let plane = Plane::from_three_points(p1, p2, p3);
    /// assert_eq!(plane.normal, XYZ::new(0.0, 0.0, 1.0));
    /// ```
    #[inline]
    pub fn from_three_points(p1: XYZ<T>, p2: XYZ<T>, p3: XYZ<T>) -> Self {
        let v1 = p2 - p1;
        let v2 = p3 - p1;
        let normal = v1.cross(v2).normalize();
        Self { origin: p1, normal }
    }

    /// 从三个点创建平面，作为旧 `Plane3` API 的兼容名称。
    #[inline]
    pub fn from_points(p1: XYZ<T>, p2: XYZ<T>, p3: XYZ<T>) -> Self {
        Self::from_three_points(p1, p2, p3)
    }

    /// 返回隐式方程 `normal · point + distance = 0` 中的常数项。
    #[inline]
    pub fn normal_distance(&self) -> T {
        T::from_f32(-1.0) * self.normal.dot(self.origin)
    }

    /// 创建标准 XY 平面（Z=0）
    #[inline]
    pub fn xy() -> Self {
        Self {
            origin: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            normal: XYZ::new(T::ZERO, T::ZERO, T::ONE),
        }
    }

    /// 创建标准 XZ 平面（Y=0）
    #[inline]
    pub fn xz() -> Self {
        Self {
            origin: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            normal: XYZ::new(T::ZERO, T::ONE, T::ZERO),
        }
    }

    /// 创建标准 YZ 平面（X=0）
    #[inline]
    pub fn yz() -> Self {
        Self {
            origin: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            normal: XYZ::new(T::ONE, T::ZERO, T::ZERO),
        }
    }

    /// 计算点到平面的有符号距离
    ///
    /// 正值表示点在法线方向一侧，负值表示在另一侧。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Plane;
    /// use rcmg_core::XYZ;
    ///
    /// let plane = Plane::xy();
    /// assert_eq!(plane.distance_to_point(XYZ::new(0.0, 0.0, 5.0)), 5.0);
    /// assert_eq!(plane.distance_to_point(XYZ::new(0.0, 0.0, -3.0)), -3.0);
    /// ```
    #[inline]
    pub fn distance_to_point(&self, point: XYZ<T>) -> T {
        (point - self.origin).dot(self.normal)
    }

    /// 将点投影到平面上
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Plane;
    /// use rcmg_core::XYZ;
    ///
    /// let plane = Plane::xy();
    /// let point = XYZ::new(3.0, 4.0, 5.0);
    /// let projected = plane.project_point(point);
    /// assert_eq!(projected, XYZ::new(3.0, 4.0, 0.0));
    /// ```
    #[inline]
    pub fn project_point(&self, point: XYZ<T>) -> XYZ<T> {
        let distance = self.distance_to_point(point);
        point - self.normal * distance
    }

    /// 判断点是否在平面上（在误差范围内）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::Plane;
    /// use rcmg_core::XYZ;
    ///
    /// let plane = Plane::xy();
    /// assert!(plane.contains_point(XYZ::new(1.0, 2.0, 0.0), 1e-6));
    /// assert!(!plane.contains_point(XYZ::new(1.0, 2.0, 1.0), 1e-6));
    /// ```
    #[inline]
    pub fn contains_point(&self, point: XYZ<T>, tolerance: T) -> bool {
        self.distance_to_point(point).abs() < tolerance
    }

    /// 反转平面的法线方向
    #[inline]
    pub fn flipped(&self) -> Self {
        Self {
            origin: self.origin,
            normal: self.normal * T::from_f32(-1.0),
        }
    }

    /// 平移平面
    #[inline]
    pub fn translated(&self, offset: XYZ<T>) -> Self {
        Self {
            origin: self.origin + offset,
            normal: self.normal,
        }
    }

    /// 判断点在平面的哪一侧
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::{Plane, PointClassification};
    /// use rcmg_core::XYZ;
    ///
    /// let plane = Plane::xy();
    /// assert_eq!(plane.classify_point(XYZ::new(0.0, 0.0, 1.0), 1e-6), PointClassification::Front);
    /// assert_eq!(plane.classify_point(XYZ::new(0.0, 0.0, -1.0), 1e-6), PointClassification::Back);
    /// assert_eq!(plane.classify_point(XYZ::new(1.0, 1.0, 0.0), 1e-6), PointClassification::OnPlane);
    /// ```
    #[inline]
    pub fn classify_point(&self, point: XYZ<T>, epsilon: T) -> PointClassification {
        let dist = self.distance_to_point(point);
        if dist > epsilon {
            PointClassification::Front
        } else if dist < T::from_f32(-1.0) * epsilon {
            PointClassification::Back
        } else {
            PointClassification::OnPlane
        }
    }
}

/// 点相对于平面的分类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointClassification {
    /// 在平面前方（法线方向）
    Front,
    /// 在平面后方
    Back,
    /// 在平面上
    OnPlane,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plane_creation() {
        let plane = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 2.0));
        assert_eq!(plane.normal, XYZ::new(0.0, 0.0, 1.0)); // 归一化
    }

    #[test]
    fn test_from_three_points() {
        let p1 = XYZ::new(0.0, 0.0, 0.0);
        let p2 = XYZ::new(1.0, 0.0, 0.0);
        let p3 = XYZ::new(0.0, 1.0, 0.0);
        let plane = Plane::from_three_points(p1, p2, p3);
        assert_eq!(plane.normal, XYZ::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_standard_planes() {
        let xy = Plane::<f32>::xy();
        assert_eq!(xy.normal, XYZ::new(0.0, 0.0, 1.0));

        let xz = Plane::<f32>::xz();
        assert_eq!(xz.normal, XYZ::new(0.0, 1.0, 0.0));

        let yz = Plane::<f32>::yz();
        assert_eq!(yz.normal, XYZ::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_distance_to_point() {
        let plane = Plane::xy();
        assert_eq!(plane.distance_to_point(XYZ::new(0.0, 0.0, 5.0)), 5.0);
        assert_eq!(plane.distance_to_point(XYZ::new(0.0, 0.0, -3.0)), -3.0);
    }

    #[test]
    fn test_project_point() {
        let plane = Plane::xy();
        let point = XYZ::new(3.0, 4.0, 5.0);
        let projected = plane.project_point(point);
        assert_eq!(projected, XYZ::new(3.0, 4.0, 0.0));
    }

    #[test]
    fn test_contains_point() {
        let plane = Plane::xy();
        assert!(plane.contains_point(XYZ::new(1.0, 2.0, 0.0), 1e-6));
        assert!(!plane.contains_point(XYZ::new(1.0, 2.0, 1.0), 1e-6));
    }

    #[test]
    fn test_flipped() {
        let plane = Plane::xy();
        let flipped = plane.flipped();
        assert_eq!(flipped.normal, XYZ::new(0.0, 0.0, -1.0));
    }

    // ========== 边界条件测试 ==========

    #[test]
    fn test_distance_to_point_on_plane() {
        let plane = Plane::<f32>::xy();
        let point = XYZ::new(5.0, 3.0, 0.0);
        assert!(plane.distance_to_point(point).abs() < 1e-6);
    }

    #[test]
    fn test_project_point_on_plane() {
        let plane = Plane::<f32>::xy();
        let point = XYZ::new(3.0, 4.0, 0.0);
        let projected = plane.project_point(point);
        assert_eq!(projected, point);
    }

    #[test]
    fn test_translated_plane() {
        let plane = Plane::<f32>::xy();
        let translated = plane.translated(XYZ::new(0.0, 0.0, 5.0));
        assert_eq!(translated.origin, XYZ::new(0.0, 0.0, 5.0));
        assert_eq!(translated.normal, plane.normal);
    }

    #[test]
    fn test_classify_point_front() {
        let plane = Plane::<f32>::xy();
        assert_eq!(
            plane.classify_point(XYZ::new(0.0, 0.0, 1.0), 1e-6),
            PointClassification::Front
        );
    }

    #[test]
    fn test_classify_point_back() {
        let plane = Plane::<f32>::xy();
        assert_eq!(
            plane.classify_point(XYZ::new(0.0, 0.0, -1.0), 1e-6),
            PointClassification::Back
        );
    }

    #[test]
    fn test_classify_point_on_plane() {
        let plane = Plane::<f32>::xy();
        assert_eq!(
            plane.classify_point(XYZ::new(1.0, 1.0, 0.0), 1e-6),
            PointClassification::OnPlane
        );
    }

    #[test]
    fn test_from_three_points_collinear() {
        // 三点共线时法线为零向量归一化后为 NaN
        let p1 = XYZ::new(0.0, 0.0, 0.0);
        let p2 = XYZ::new(1.0, 0.0, 0.0);
        let p3 = XYZ::new(2.0, 0.0, 0.0);
        let plane = Plane::<f32>::from_three_points(p1, p2, p3);
        // 叉积为零，归一化后为 NaN
        assert!(plane.normal.x.is_nan() || plane.normal.y.is_nan() || plane.normal.z.is_nan());
    }

    #[test]
    fn test_flipped_twice() {
        let plane = Plane::<f32>::xy();
        let flipped_twice = plane.flipped().flipped();
        assert!((flipped_twice.normal.x - plane.normal.x).abs() < 1e-6);
        assert!((flipped_twice.normal.y - plane.normal.y).abs() < 1e-6);
        assert!((flipped_twice.normal.z - plane.normal.z).abs() < 1e-6);
    }

    #[test]
    fn test_from_point_normal_alias() {
        let plane1 = Plane::<f32>::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));
        let plane2 = Plane::<f32>::from_point_normal(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));
        assert_eq!(plane1.origin, plane2.origin);
        assert_eq!(plane1.normal, plane2.normal);
    }
}
