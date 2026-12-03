//! 三角形类型（Triangle2 和 Triangle3）

use crate::{Point2, Point3};
use rcmg_core::{FloatScalar, Scalar, Vec2, Vec3};

/// 二维三角形
///
/// # 语义
///
/// `Triangle2<T>` 表示二维空间中的**三角形**。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - CGAL: `Triangle_2<K>`
///
/// # 内存布局
///
/// ```text
/// [a: Point2<T>, b: Point2<T>, c: Point2<T>]
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_geometry::{Point2, Triangle2};
///
/// let tri = Triangle2::new(
///     Point2::new(0.0, 0.0),
///     Point2::new(4.0, 0.0),
///     Point2::new(2.0, 3.0),
/// );
///
/// assert_eq!(tri.area(), 6.0);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Triangle2<T = f32> {
    /// 顶点 A
    pub a: Point2<T>,
    /// 顶点 B
    pub b: Point2<T>,
    /// 顶点 C
    pub c: Point2<T>,
}

impl<T: Scalar> Triangle2<T> {
    /// 创建新三角形
    #[inline]
    pub const fn new(a: Point2<T>, b: Point2<T>, c: Point2<T>) -> Self {
        Self { a, b, c }
    }

    /// 获取顶点数组
    #[inline]
    pub fn vertices(&self) -> [Point2<T>; 3] {
        [self.a, self.b, self.c]
    }

    /// 获取边向量
    #[inline]
    pub fn edges(&self) -> [Vec2<T>; 3] {
        [self.b - self.a, self.c - self.b, self.a - self.c]
    }

    /// 计算重心（质心）
    #[inline]
    pub fn centroid(&self) -> Point2<T> {
        let one_third = T::from_f32(1.0 / 3.0);
        Point2::new(
            (self.a.x() + self.b.x() + self.c.x()) * one_third,
            (self.a.y() + self.b.y() + self.c.y()) * one_third,
        )
    }
}

// 浮点数专用方法
impl<T: FloatScalar> Triangle2<T> {
    /// 计算面积（有符号）
    ///
    /// 正值表示逆时针方向，负值表示顺时针方向
    #[inline]
    pub fn signed_area(&self) -> T {
        let ab = self.b - self.a;
        let ac = self.c - self.a;
        ab.cross(ac) * T::from_f32(0.5)
    }

    /// 计算面积（绝对值）
    #[inline]
    pub fn area(&self) -> T {
        self.signed_area().abs()
    }

    /// 计算周长
    #[inline]
    pub fn perimeter(&self) -> T {
        self.a.distance(&self.b) + self.b.distance(&self.c) + self.c.distance(&self.a)
    }

    /// 判断点是否在三角形内（使用重心坐标）
    #[inline]
    pub fn contains_point(&self, p: &Point2<T>) -> bool {
        let (u, v, w) = self.barycentric(p);
        u >= T::ZERO && v >= T::ZERO && w >= T::ZERO
    }

    /// 计算点的重心坐标
    ///
    /// 返回 (u, v, w)，满足 p = u*a + v*b + w*c，且 u + v + w = 1
    #[inline]
    pub fn barycentric(&self, p: &Point2<T>) -> (T, T, T) {
        let v0 = self.b - self.a;
        let v1 = self.c - self.a;
        let v2 = *p - self.a;

        let d00 = v0.dot(v0);
        let d01 = v0.dot(v1);
        let d11 = v1.dot(v1);
        let d20 = v2.dot(v0);
        let d21 = v2.dot(v1);

        let denom = d00 * d11 - d01 * d01;
        let v = (d11 * d20 - d01 * d21) / denom;
        let w = (d00 * d21 - d01 * d20) / denom;
        let u = T::ONE - v - w;

        (u, v, w)
    }

    /// 计算外接圆圆心
    #[inline]
    pub fn circumcenter(&self) -> Point2<T> {
        let ax = self.a.x();
        let ay = self.a.y();
        let bx = self.b.x();
        let by = self.b.y();
        let cx = self.c.x();
        let cy = self.c.y();

        let d = T::from_f32(2.0) * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));

        let ux = ((ax * ax + ay * ay) * (by - cy)
            + (bx * bx + by * by) * (cy - ay)
            + (cx * cx + cy * cy) * (ay - by))
            / d;

        let uy = ((ax * ax + ay * ay) * (cx - bx)
            + (bx * bx + by * by) * (ax - cx)
            + (cx * cx + cy * cy) * (bx - ax))
            / d;

        Point2::new(ux, uy)
    }

    /// 计算外接圆半径
    #[inline]
    pub fn circumradius(&self) -> T {
        let a = self.b.distance(&self.c);
        let b = self.c.distance(&self.a);
        let c = self.a.distance(&self.b);

        (a * b * c) / (T::from_f32(4.0) * self.area())
    }
}

/// 三维三角形
///
/// # 语义
///
/// `Triangle3<T>` 表示三维空间中的**三角形**。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - CGAL: `Triangle_3<K>`
///
/// # 内存布局
///
/// ```text
/// [a: Point3<T>, b: Point3<T>, c: Point3<T>]
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_geometry::{Point3, Triangle3};
///
/// let tri = Triangle3::new(
///     Point3::new(0.0, 0.0, 0.0),
///     Point3::new(4.0, 0.0, 0.0),
///     Point3::new(2.0, 3.0, 0.0),
/// );
///
/// assert_eq!(tri.area(), 6.0);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Triangle3<T = f32> {
    /// 顶点 A
    pub a: Point3<T>,
    /// 顶点 B
    pub b: Point3<T>,
    /// 顶点 C
    pub c: Point3<T>,
}

impl<T: Scalar> Triangle3<T> {
    /// 创建新三角形
    #[inline]
    pub const fn new(a: Point3<T>, b: Point3<T>, c: Point3<T>) -> Self {
        Self { a, b, c }
    }

    /// 获取顶点数组
    #[inline]
    pub fn vertices(&self) -> [Point3<T>; 3] {
        [self.a, self.b, self.c]
    }

    /// 获取边向量
    #[inline]
    pub fn edges(&self) -> [Vec3<T>; 3] {
        [self.b - self.a, self.c - self.b, self.a - self.c]
    }

    /// 计算重心（质心）
    #[inline]
    pub fn centroid(&self) -> Point3<T> {
        let one_third = T::from_f32(1.0 / 3.0);
        Point3::new(
            (self.a.x() + self.b.x() + self.c.x()) * one_third,
            (self.a.y() + self.b.y() + self.c.y()) * one_third,
            (self.a.z() + self.b.z() + self.c.z()) * one_third,
        )
    }
}

// 浮点数专用方法
impl<T: FloatScalar> Triangle3<T> {
    /// 计算法向量（未归一化）
    #[inline]
    pub fn normal_unnormalized(&self) -> Vec3<T> {
        let ab = self.b - self.a;
        let ac = self.c - self.a;
        ab.cross(ac)
    }

    /// 计算单位法向量
    #[inline]
    pub fn normal(&self) -> Vec3<T> {
        self.normal_unnormalized().normalize()
    }

    /// 计算面积
    #[inline]
    pub fn area(&self) -> T {
        self.normal_unnormalized().length() * T::from_f32(0.5)
    }

    /// 计算周长
    #[inline]
    pub fn perimeter(&self) -> T {
        self.a.distance(&self.b) + self.b.distance(&self.c) + self.c.distance(&self.a)
    }

    /// 判断点是否在三角形内（使用重心坐标）
    ///
    /// 注意：此方法假设点在三角形所在平面上
    #[inline]
    pub fn contains_point(&self, p: &Point3<T>) -> bool {
        let (u, v, w) = Point3::barycentric(&self.a, &self.b, &self.c, p);
        u >= T::ZERO && v >= T::ZERO && w >= T::ZERO
    }

    /// 点到闭三角形的最近点；缩放后求平面投影，精确退化回到三条闭边。
    /// 输入差向量及结果须可表示，不以绝对 epsilon 折叠微小三角形。
    #[inline]
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T> {
        let ab = self.b - self.a;
        let ac = self.c - self.a;
        let scale = [ab.x(), ab.y(), ab.z(), ac.x(), ac.y(), ac.z()]
            .into_iter()
            .fold(T::ZERO, |s, v| s.max(v.abs()));
        if scale > T::ZERO {
            let u = ab / scale;
            let v = ac / scale;
            let n = u.cross(v);
            let norm = n.dot(n);
            if norm > T::ZERO {
                let local = (*p - self.a) / scale;
                let projected = local - n * (local.dot(n) / norm);
                let b = projected.cross(v).dot(n) / norm;
                let c = u.cross(projected).dot(n) / norm;
                if b >= T::ZERO && c >= T::ZERO && b + c <= T::ONE {
                    return self.a + projected * scale;
                }
            }
        }
        let mut closest = self.a;
        let mut distance = T::ZERO;
        for (i, (a, b)) in [(self.a, self.b), (self.b, self.c), (self.c, self.a)]
            .into_iter()
            .enumerate()
        {
            let pair =
                crate::segment_pair::closest_segment_pair(a.inner, b.inner, p.inner, p.inner);
            if i == 0 || pair.squared_distance < distance {
                closest = Point3::from_xyz(pair.points[0]);
                distance = pair.squared_distance;
            }
        }
        closest
    }

    /// 计算点到三角形的距离
    #[inline]
    pub fn distance_to_point(&self, p: &Point3<T>) -> T {
        let closest = self.closest_point(p);
        p.distance(&closest)
    }

    /// 计算外接圆圆心
    #[inline]
    pub fn circumcenter(&self) -> Point3<T> {
        let ab = self.b - self.a;
        let ac = self.c - self.a;

        // 求两条垂直平分线的交点
        // 这里使用简化算法
        let d = ab.dot(ab);
        let e = ac.dot(ac);
        let f = ab.dot(ac);

        let denom = T::from_f32(2.0) * (d * e - f * f);
        let s = (e * d - f * e) / denom;
        let t = (d * e - f * d) / denom;

        self.a + ab * s + ac * t
    }

    /// 计算外接圆半径
    #[inline]
    pub fn circumradius(&self) -> T {
        let a = self.b.distance(&self.c);
        let b = self.c.distance(&self.a);
        let c = self.a.distance(&self.b);

        (a * b * c) / (T::from_f32(4.0) * self.area())
    }
}

#[cfg(test)]
mod tests;
