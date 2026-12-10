//! 共用的支撑映射；EPA 保留实际消费的 f32 支撑入口。
use rcmg_core::{XYZ, reduction::norm};
use rcmg_geometry::{AABB, Sphere};

/// 非空紧凸集的极值映射，方向无量纲，坐标单位 m。
pub trait SupportFunction {
    /// 原 f32 极值点入口，仍由 EPA 消费；方向必须非零且有限。
    fn support(&self, direction: XYZ<f32>) -> XYZ<f32>;

    /// GJK 相对工作原点的支撑；默认适配原 f32 合同，不提高其精度。
    /// 自定义映射可在 f64 相对坐标计算同一凸集的真实极值点。
    fn support_relative(&self, direction: XYZ<f64>, origin_m: XYZ<f64>) -> XYZ<f64> {
        widen(self.support(XYZ::new(
            direction.x as f32,
            direction.y as f32,
            direction.z as f32,
        ))) - origin_m
    }

    /// 稳定的工作原点候选；不要求是几何中心。
    fn reference_point(&self) -> XYZ<f64> {
        widen(self.support(XYZ::new(1.0, 0.0, 0.0)))
    }

    /// 内置形状查询前验证；自定义映射负责自己的合法凸集合同。
    fn is_valid(&self) -> bool {
        true
    }
}

impl SupportFunction for Sphere<f32> {
    fn support(&self, direction: XYZ<f32>) -> XYZ<f32> {
        // EPA 真实消费原 f32 求值与零方向约定；GJK 走下面独立的相对计算边界。
        let normalized = direction.normalize();
        XYZ::new(self.center.x(), self.center.y(), self.center.z()) + normalized * self.radius
    }
    fn support_relative(&self, direction: XYZ<f64>, origin_m: XYZ<f64>) -> XYZ<f64> {
        self.reference_point() - origin_m + unit(direction) * f64::from(self.radius)
    }
    fn reference_point(&self) -> XYZ<f64> {
        widen(XYZ::new(self.center.x(), self.center.y(), self.center.z()))
    }
    fn is_valid(&self) -> bool {
        finite(self.reference_point()) && self.radius.is_finite() && self.radius >= 0.0
    }
}

impl SupportFunction for AABB {
    fn support(&self, direction: XYZ<f32>) -> XYZ<f32> {
        // 保留原 EPA 对正/负零方向的既有极值选择，不能随 GJK 改变其初始四面体。
        let axis = |low, high, d: f32| if d.signum() > 0.0 { high } else { low };
        XYZ::new(
            axis(self.min.x, self.max.x, direction.x),
            axis(self.min.y, self.max.y, direction.y),
            axis(self.min.z, self.max.z, direction.z),
        )
    }
    fn support_relative(&self, direction: XYZ<f64>, origin_m: XYZ<f64>) -> XYZ<f64> {
        XYZ::new(
            axis(f64::from(self.min.x), f64::from(self.max.x), direction.x) - origin_m.x,
            axis(f64::from(self.min.y), f64::from(self.max.y), direction.y) - origin_m.y,
            axis(f64::from(self.min.z), f64::from(self.max.z), direction.z) - origin_m.z,
        )
    }
    fn reference_point(&self) -> XYZ<f64> {
        widen(self.min)
    }
    fn is_valid(&self) -> bool {
        finite(widen(self.min))
            && finite(widen(self.max))
            && self.min.x <= self.max.x
            && self.min.y <= self.max.y
            && self.min.z <= self.max.z
    }
}

fn axis<T: PartialOrd + Default + Copy>(low: T, high: T, direction: T) -> T {
    if direction > T::default() { high } else { low }
}
pub(super) fn widen(p: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z))
}
pub(super) fn finite(p: XYZ<f64>) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}
pub(super) fn unit(p: XYZ<f64>) -> XYZ<f64> {
    let length = norm(p.into_iter());
    if length == 0.0 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        p / length
    }
}
