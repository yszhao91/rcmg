//! 圆柱体几何
//!
//! 提供圆柱体的创建、体积计算和点包含测试

use crate::Point3;
use rcmg_core::{FloatScalar, Scalar, Vec3};

/// 圆柱体
///
/// 由底面中心、轴向方向、半径和高度定义。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cylinder<T: Scalar = f32> {
    /// 底面中心点
    pub base: Point3<T>,
    /// 轴向方向（应该是单位向量）
    pub axis: Vec3<T>,
    /// 半径
    pub radius: T,
    /// 高度
    pub height: T,
}

impl<T: Scalar> Cylinder<T> {
    /// 创建新的圆柱体
    pub fn new(base: Point3<T>, axis: Vec3<T>, radius: T, height: T) -> Self {
        Self {
            base,
            axis,
            radius,
            height,
        }
    }

    /// 创建沿 Z 轴的圆柱体
    pub fn along_z(center: Point3<T>, radius: T, height: T) -> Self
    where
        T: FloatScalar,
    {
        let half_height = height * T::from_f32(0.5);
        Self {
            base: center - Vec3::new(T::zero(), T::zero(), half_height),
            axis: Vec3::new(T::zero(), T::zero(), T::one()),
            radius,
            height,
        }
    }

    /// 获取顶面中心点
    pub fn top(&self) -> Point3<T>
    where
        T: FloatScalar,
    {
        self.base + self.axis * self.height
    }

    /// 计算体积
    pub fn volume(&self) -> T
    where
        T: FloatScalar,
    {
        let pi = T::from_f32(core::f32::consts::PI);
        pi * self.radius * self.radius * self.height
    }

    /// 计算侧面积
    pub fn lateral_area(&self) -> T
    where
        T: FloatScalar,
    {
        let pi = T::from_f32(core::f32::consts::PI);
        let two = T::one() + T::one();
        two * pi * self.radius * self.height
    }

    /// 计算表面积（包括两个底面）
    pub fn surface_area(&self) -> T
    where
        T: FloatScalar,
    {
        let pi = T::from_f32(core::f32::consts::PI);
        let two = T::one() + T::one();
        two * pi * self.radius * (self.radius + self.height)
    }

    /// 判断点是否在圆柱体内
    pub fn contains_point(&self, point: &Point3<T>) -> bool
    where
        T: FloatScalar,
    {
        let d = *point - self.base;
        let proj = d.dot(self.axis);

        // 检查高度范围
        if proj < T::zero() || proj > self.height {
            return false;
        }

        // 检查径向距离
        let radial = d - self.axis * proj;
        radial.length_squared() <= self.radius * self.radius
    }

    /// 点到有限封闭圆柱表面的最近点。轴须单位化，半径/高度须有限非负。
    /// 最近点不唯一时任选有效边界；绝对坐标结果受 T 的表示精度限制。
    pub fn closest_point(&self, point: &Point3<T>) -> Point3<T>
    where
        T: FloatScalar,
    {
        self.base + self.closest_offset(point)
    }

    /// 最近边界先保持为基点相对位移，距离不能经过绝对坐标舍入。
    fn closest_offset(&self, point: &Point3<T>) -> Vec3<T>
    where
        T: FloatScalar,
    {
        let d = *point - self.base;
        let axial = d.dot(self.axis);
        let height = axial.max(T::ZERO).min(self.height);
        let radial = d - self.axis * axial;
        let axis = rcmg_core::XYZ::new(self.axis.x(), self.axis.y(), self.axis.z());
        let radial_xyz = rcmg_core::XYZ::new(radial.x(), radial.y(), radial.z());
        let radial_length = crate::projection::scaled_length(radial_xyz);
        let direction =
            crate::projection::unit_or(radial_xyz, crate::projection::radial_direction(axis));
        let direction = Vec3::new(direction.x, direction.y, direction.z);
        let disk_radial = if radial_length > self.radius {
            direction * self.radius
        } else {
            radial
        };
        let side = self.axis * height + direction * self.radius;
        let base = disk_radial;
        let top = self.axis * self.height + disk_radial;
        let length = |delta: Vec3<T>| {
            crate::projection::scaled_length(rcmg_core::XYZ::new(delta.x(), delta.y(), delta.z()))
        };
        let mut closest = base;
        let mut distance = length(d - base);
        for candidate in [top, side] {
            let candidate_distance = length(d - candidate);
            if candidate_distance < distance {
                closest = candidate;
                distance = candidate_distance;
            }
        }
        closest
    }

    /// 到有限封闭圆柱表面的距离；在局部位移中计算以保留大偏移下的小半径。
    pub fn distance_to_point(&self, point: &Point3<T>) -> T
    where
        T: FloatScalar,
    {
        let delta = (*point - self.base) - self.closest_offset(point);
        crate::projection::scaled_length(rcmg_core::XYZ::new(delta.x(), delta.y(), delta.z()))
    }
}

#[cfg(test)]
mod tests;
