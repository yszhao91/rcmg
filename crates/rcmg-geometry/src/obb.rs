//! 有向包围盒（OBB）
//!
//! 提供旋转包围盒的创建、碰撞检测和点包含测试

use crate::Point3;
use rcmg_core::{FloatScalar, Mat3, Scalar, SignedScalar, Vec3};

/// 有向包围盒（Oriented Bounding Box）
///
/// OBB 由中心点、三个局部坐标轴和三个半轴长度定义。
/// 相比 AABB，OBB 可以更紧密地包围旋转后的物体。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OBB<T: Scalar = f32> {
    /// 中心点
    pub center: Point3<T>,
    /// 局部坐标轴（列向量，应该是正交归一化的）
    pub axes: Mat3<T>,
    /// 半轴长度（沿每个局部轴的半长度）
    pub half_extents: Vec3<T>,
}

impl<T: SignedScalar> OBB<T> {
    /// 创建新的 OBB
    pub fn new(center: Point3<T>, axes: Mat3<T>, half_extents: Vec3<T>) -> Self {
        Self {
            center,
            axes,
            half_extents,
        }
    }

    /// 从中心点和半轴长度创建轴对齐的 OBB
    pub fn from_aabb(center: Point3<T>, half_extents: Vec3<T>) -> Self
    where
        T: FloatScalar,
    {
        Self {
            center,
            axes: Mat3::identity(),
            half_extents,
        }
    }

    /// 获取 OBB 的 8 个顶点
    pub fn vertices(&self) -> [Point3<T>; 8]
    where
        T: FloatScalar,
    {
        let x_axis = Vec3::from_xyz(self.axes.x_axis);
        let y_axis = Vec3::from_xyz(self.axes.y_axis);
        let z_axis = Vec3::from_xyz(self.axes.z_axis);

        let hx = self.half_extents.x();
        let hy = self.half_extents.y();
        let hz = self.half_extents.z();

        [
            self.center + x_axis * hx + y_axis * hy + z_axis * hz,
            self.center + x_axis * hx + y_axis * hy - z_axis * hz,
            self.center + x_axis * hx - y_axis * hy + z_axis * hz,
            self.center + x_axis * hx - y_axis * hy - z_axis * hz,
            self.center - x_axis * hx + y_axis * hy + z_axis * hz,
            self.center - x_axis * hx + y_axis * hy - z_axis * hz,
            self.center - x_axis * hx - y_axis * hy + z_axis * hz,
            self.center - x_axis * hx - y_axis * hy - z_axis * hz,
        ]
    }

    /// 判断点是否在 OBB 内
    pub fn contains_point(&self, point: &Point3<T>) -> bool
    where
        T: FloatScalar,
    {
        let d = *point - self.center;

        let x_axis = Vec3::from_xyz(self.axes.x_axis);
        let y_axis = Vec3::from_xyz(self.axes.y_axis);
        let z_axis = Vec3::from_xyz(self.axes.z_axis);

        let proj_x = d.dot(x_axis).abs();
        let proj_y = d.dot(y_axis).abs();
        let proj_z = d.dot(z_axis).abs();

        proj_x <= self.half_extents.x()
            && proj_y <= self.half_extents.y()
            && proj_z <= self.half_extents.z()
    }

    /// 计算 OBB 的体积
    pub fn volume(&self) -> T
    where
        T: FloatScalar,
    {
        let two = T::one() + T::one();
        let eight = two * two * two;
        self.half_extents.x() * self.half_extents.y() * self.half_extents.z() * eight
    }

    /// 计算点到 OBB 的最近点
    pub fn closest_point(&self, point: &Point3<T>) -> Point3<T>
    where
        T: FloatScalar,
    {
        let d = *point - self.center;
        let mut result = self.center;

        let x_axis = Vec3::from_xyz(self.axes.x_axis);
        let y_axis = Vec3::from_xyz(self.axes.y_axis);
        let z_axis = Vec3::from_xyz(self.axes.z_axis);

        let hx = self.half_extents.x();
        let hy = self.half_extents.y();
        let hz = self.half_extents.z();

        let proj_x = d.dot(x_axis).max(T::zero() - hx).min(hx);
        let proj_y = d.dot(y_axis).max(T::zero() - hy).min(hy);
        let proj_z = d.dot(z_axis).max(T::zero() - hz).min(hz);

        result = result + x_axis * proj_x;
        result = result + y_axis * proj_y;
        result = result + z_axis * proj_z;

        result
    }

    /// 计算点到 OBB 的距离
    pub fn distance_to_point(&self, point: &Point3<T>) -> T
    where
        T: FloatScalar,
    {
        let closest = self.closest_point(point);
        closest.distance(point)
    }

    /// 判断两个 OBB 是否相交（使用分离轴定理 SAT）
    pub fn intersects(&self, other: &OBB<T>) -> bool
    where
        T: FloatScalar,
    {
        // 分离轴定理：如果存在一个轴，使得两个 OBB 在该轴上的投影不重叠，则它们不相交
        // 需要测试 15 个潜在的分离轴：
        // - 6 个面法线（每个 OBB 的 3 个轴）
        // - 9 个边叉积（3x3 组合）

        let axes_a = [
            Vec3::new(self.axes.x_axis.x, self.axes.x_axis.y, self.axes.x_axis.z),
            Vec3::new(self.axes.y_axis.x, self.axes.y_axis.y, self.axes.y_axis.z),
            Vec3::new(self.axes.z_axis.x, self.axes.z_axis.y, self.axes.z_axis.z),
        ];

        let axes_b = [
            Vec3::new(
                other.axes.x_axis.x,
                other.axes.x_axis.y,
                other.axes.x_axis.z,
            ),
            Vec3::new(
                other.axes.y_axis.x,
                other.axes.y_axis.y,
                other.axes.y_axis.z,
            ),
            Vec3::new(
                other.axes.z_axis.x,
                other.axes.z_axis.y,
                other.axes.z_axis.z,
            ),
        ];

        let t = other.center - self.center;

        // 测试 A 的面法线
        for i in 0..3 {
            if !self.test_axis(&axes_a[i], &axes_a, &axes_b, &t, other) {
                return false;
            }
        }

        // 测试 B 的面法线
        for i in 0..3 {
            if !self.test_axis(&axes_b[i], &axes_a, &axes_b, &t, other) {
                return false;
            }
        }

        // 测试边叉积
        for i in 0..3 {
            for j in 0..3 {
                let axis = axes_a[i].cross(axes_b[j]);
                let length_sq = axis.length_squared();
                let epsilon = T::from_f32(1e-6);
                if length_sq > epsilon {
                    let axis_normalized = axis * (T::one() / length_sq.sqrt());
                    if !self.test_axis(&axis_normalized, &axes_a, &axes_b, &t, other) {
                        return false;
                    }
                }
            }
        }

        true
    }

    fn test_axis(
        &self,
        axis: &Vec3<T>,
        axes_a: &[Vec3<T>; 3],
        axes_b: &[Vec3<T>; 3],
        t: &Vec3<T>,
        other: &OBB<T>,
    ) -> bool
    where
        T: FloatScalar,
    {
        let ra = self.half_extents.x() * axes_a[0].dot(*axis).abs()
            + self.half_extents.y() * axes_a[1].dot(*axis).abs()
            + self.half_extents.z() * axes_a[2].dot(*axis).abs();

        let rb = other.half_extents.x() * axes_b[0].dot(*axis).abs()
            + other.half_extents.y() * axes_b[1].dot(*axis).abs()
            + other.half_extents.z() * axes_b[2].dot(*axis).abs();

        let distance = t.dot(*axis).abs();

        distance <= ra + rb
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_obb_creation() {
        let center = Point3::new(1.0, 2.0, 3.0);
        let axes = Mat3::identity();
        let half_extents = Vec3::new(1.0, 2.0, 3.0);
        let obb = OBB::new(center, axes, half_extents);

        assert_eq!(obb.center, center);
        assert_eq!(obb.half_extents, half_extents);
    }

    #[test]
    fn test_obb_from_aabb() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 2.0, 3.0);
        let obb = OBB::from_aabb(center, half_extents);

        assert_eq!(obb.center, center);
        assert_eq!(obb.half_extents, half_extents);
        assert_eq!(obb.axes, Mat3::identity());
    }

    #[test]
    fn test_obb_vertices() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 1.0, 1.0);
        let obb = OBB::from_aabb(center, half_extents);

        let vertices = obb.vertices();
        assert_eq!(vertices.len(), 8);

        // 验证顶点在正确的位置
        assert!(vertices.contains(&Point3::new(1.0, 1.0, 1.0)));
        assert!(vertices.contains(&Point3::new(-1.0, -1.0, -1.0)));
    }

    #[test]
    fn test_obb_contains_point() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 1.0, 1.0);
        let obb = OBB::from_aabb(center, half_extents);

        assert!(obb.contains_point(&Point3::new(0.0, 0.0, 0.0)));
        assert!(obb.contains_point(&Point3::new(0.5, 0.5, 0.5)));
        assert!(obb.contains_point(&Point3::new(1.0, 1.0, 1.0)));
        assert!(!obb.contains_point(&Point3::new(1.1, 0.0, 0.0)));
        assert!(!obb.contains_point(&Point3::new(2.0, 0.0, 0.0)));
    }

    #[test]
    fn test_obb_volume() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 2.0, 3.0);
        let obb = OBB::from_aabb(center, half_extents);

        assert_relative_eq!(obb.volume(), 48.0, epsilon = 1e-6);
    }

    #[test]
    fn test_obb_closest_point_inside() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 1.0, 1.0);
        let obb = OBB::from_aabb(center, half_extents);

        let point = Point3::new(0.5, 0.5, 0.5);
        let closest = obb.closest_point(&point);

        assert_relative_eq!(closest.x(), 0.5, epsilon = 1e-6);
        assert_relative_eq!(closest.y(), 0.5, epsilon = 1e-6);
        assert_relative_eq!(closest.z(), 0.5, epsilon = 1e-6);
    }

    #[test]
    fn test_obb_closest_point_outside() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 1.0, 1.0);
        let obb = OBB::from_aabb(center, half_extents);

        let point = Point3::new(2.0, 0.0, 0.0);
        let closest = obb.closest_point(&point);

        assert_relative_eq!(closest.x(), 1.0, epsilon = 1e-6);
        assert_relative_eq!(closest.y(), 0.0, epsilon = 1e-6);
        assert_relative_eq!(closest.z(), 0.0, epsilon = 1e-6);
    }

    #[test]
    fn test_obb_distance_to_point() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 1.0, 1.0);
        let obb = OBB::from_aabb(center, half_extents);

        let point_inside = Point3::new(0.5, 0.5, 0.5);
        assert_relative_eq!(obb.distance_to_point(&point_inside), 0.0, epsilon = 1e-6);

        let point_outside = Point3::new(2.0, 0.0, 0.0);
        assert_relative_eq!(obb.distance_to_point(&point_outside), 1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_obb_intersects_self() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 1.0, 1.0);
        let obb = OBB::from_aabb(center, half_extents);

        assert!(obb.intersects(&obb));
    }

    #[test]
    fn test_obb_intersects_overlapping() {
        let obb1 = OBB::from_aabb(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        let obb2 = OBB::from_aabb(Point3::new(0.5, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));

        assert!(obb1.intersects(&obb2));
        assert!(obb2.intersects(&obb1));
    }

    #[test]
    fn test_obb_intersects_separated() {
        let obb1 = OBB::from_aabb(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        let obb2 = OBB::from_aabb(Point3::new(3.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));

        assert!(!obb1.intersects(&obb2));
        assert!(!obb2.intersects(&obb1));
    }

    #[test]
    fn test_obb_intersects_touching() {
        let obb1 = OBB::from_aabb(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
        let obb2 = OBB::from_aabb(Point3::new(2.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));

        assert!(obb1.intersects(&obb2));
    }
}
