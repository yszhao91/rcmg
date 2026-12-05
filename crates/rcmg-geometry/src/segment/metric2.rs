//! 二维线段浮点度量；共享投影内核，策略仅控制短段是否退化为起点。
use super::Segment2;
use crate::Point2;
use rcmg_core::{FloatScalar, Vec2};

// 浮点数专用方法
impl<T: FloatScalar> Segment2<T> {
    /// 长度
    #[inline]
    pub fn length(&self) -> T {
        self.start.distance(&self.end)
    }

    /// 获取单位方向向量
    #[inline]
    pub fn unit_direction(&self) -> Vec2<T> {
        self.direction().normalize()
    }

    /// 计算点到线段的最近点
    #[inline(always)]
    pub fn closest_point(&self, p: &Point2<T>) -> Point2<T> {
        let v = self.direction();
        let w = *p - self.start;

        let c1 = w.dot(v);
        if c1 <= T::ZERO {
            return self.start;
        }

        let c2 = v.dot(v);
        if c1 >= c2 {
            return self.end;
        }

        let t = c1 / c2;
        self.point_at(t)
    }

    /// 计算点到线段的距离
    #[inline]
    pub fn distance_to_point(&self, p: &Point2<T>) -> T {
        let closest = self.closest_point(p);
        p.distance(&closest)
    }

    /// 判断点是否在线段上（带容差）
    #[inline]
    pub fn contains_point(&self, p: &Point2<T>, epsilon: T) -> bool {
        self.distance_to_point(p) < epsilon
    }
}

impl<T: FloatScalar> Segment2<T> {
    /// 点到有限线段的平方距离；坐标为m时返回m²，零长段按起点处理。
    /// 与closest_point共享同一投影核，端点直接取原值，避免消减重建误差。
    #[inline(always)]
    pub fn distance_squared_to_point(&self, point: &Point2<T>) -> T {
        self.distance_squared_to_point_with_degeneracy(point, T::ZERO)
    }

    /// 调用方显式选择短段退化阈值（m²）；不把业务epsilon固化到公共度量。
    /// 阈值应有限非负；与其它低层度量相同，中间算术须可表示。
    /// Spatial的已校验查询端口负责将非有限输入/数值范围失败显式报错。
    #[inline(always)]
    pub fn distance_squared_to_point_with_degeneracy(
        &self,
        point: &Point2<T>,
        minimum_length_squared: T,
    ) -> T {
        if self.length_squared() <= minimum_length_squared {
            self.start.distance_squared(point)
        } else {
            self.closest_point(point).distance_squared(point)
        }
    }
}
