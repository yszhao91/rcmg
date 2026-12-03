//! 圆弧和椭圆弧模块
//!
//! 提供圆弧和椭圆弧的定义与求值。

use rcmg_core::{FloatScalar, XYZ};

/// 圆弧
///
/// 由圆心、半径、起始角度、终止角度和法向量定义。
///
/// # 示例
///
/// ```
/// use rcmg_curve::CircleArc;
/// use rcmg_core::XYZ;
///
/// let arc = CircleArc::new(
///     XYZ::new(0.0, 0.0, 0.0),  // 圆心
///     1.0,                       // 半径
///     0.0,                       // 起始角度
///     std::f32::consts::PI,      // 终止角度
///     XYZ::new(0.0, 0.0, 1.0),  // 法向量（Z 轴）
/// );
///
/// let start = arc.evaluate(0.0);
/// let end = arc.evaluate(1.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircleArc<T: FloatScalar> {
    /// 圆心
    pub center: XYZ<T>,
    /// 半径
    pub radius: T,
    /// 起始角度（弧度）
    pub start_angle: T,
    /// 终止角度（弧度）
    pub end_angle: T,
    /// 法向量（定义圆弧平面）
    pub normal: XYZ<T>,
}

impl<T: FloatScalar> CircleArc<T> {
    /// 创建新的圆弧
    ///
    /// # 参数
    ///
    /// - `center`: 圆心
    /// - `radius`: 半径
    /// - `start_angle`: 起始角度（弧度）
    /// - `end_angle`: 终止角度（弧度）
    /// - `normal`: 法向量（定义圆弧平面）
    pub fn new(center: XYZ<T>, radius: T, start_angle: T, end_angle: T, normal: XYZ<T>) -> Self {
        assert!(radius > T::zero(), "半径必须大于 0");
        Self {
            center,
            radius,
            start_angle,
            end_angle,
            normal: normal.normalize(),
        }
    }

    /// 创建完整圆
    pub fn full_circle(center: XYZ<T>, radius: T, normal: XYZ<T>) -> Self {
        let two_pi = T::from_f32(2.0 * core::f32::consts::PI);
        Self::new(center, radius, T::zero(), two_pi, normal)
    }

    /// 在参数 t 处求值
    ///
    /// # 参数
    ///
    /// - `t`: 参数值，范围 [0, 1]
    pub fn evaluate(&self, t: T) -> XYZ<T> {
        let angle = self.start_angle + (self.end_angle - self.start_angle) * t;

        // 计算局部坐标系
        let (u, v) = self.local_frame();

        // 在局部坐标系中计算点
        let x = angle.cos() * self.radius;
        let y = angle.sin() * self.radius;

        // 转换到全局坐标系
        self.center + u * x + v * y
    }

    /// 计算切向量
    pub fn tangent(&self, t: T) -> XYZ<T> {
        let angle = self.start_angle + (self.end_angle - self.start_angle) * t;
        let (u, v) = self.local_frame();

        let dx = T::zero() - angle.sin();
        let dy = angle.cos();

        (u * dx + v * dy).normalize()
    }

    /// 计算法向量（指向圆心）
    pub fn normal(&self, t: T) -> XYZ<T> {
        let point = self.evaluate(t);
        (self.center - point).normalize()
    }

    /// 计算曲率（圆弧的曲率是常数）
    pub fn curvature(&self) -> T {
        T::one() / self.radius
    }

    /// 计算弧长
    pub fn arc_length(&self) -> T {
        let angle_span = (self.end_angle - self.start_angle).abs();
        self.radius * angle_span
    }

    /// 获取局部坐标系（U, V 轴）
    fn local_frame(&self) -> (XYZ<T>, XYZ<T>) {
        // 选择一个不平行于法向量的向量
        let up = if self.normal.z.abs() > T::from_f32(0.9) {
            XYZ::new(T::one(), T::zero(), T::zero())
        } else {
            XYZ::new(T::zero(), T::zero(), T::one())
        };

        // 构建右手坐标系
        let v = self.normal.cross(up).normalize();
        let u = v.cross(self.normal).normalize();

        (u, v)
    }
}

/// 椭圆弧
///
/// 由圆心、长轴半径、短轴半径、起始角度、终止角度和法向量定义。
///
/// # 示例
///
/// ```
/// use rcmg_curve::EllipseArc;
/// use rcmg_core::XYZ;
///
/// let arc = EllipseArc::new(
///     XYZ::new(0.0, 0.0, 0.0),  // 圆心
///     2.0,                       // 长轴半径
///     1.0,                       // 短轴半径
///     0.0,                       // 起始角度
///     std::f32::consts::PI,      // 终止角度
///     XYZ::new(0.0, 0.0, 1.0),  // 法向量
/// );
///
/// let point = arc.evaluate(0.5);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EllipseArc<T: FloatScalar> {
    /// 圆心
    pub center: XYZ<T>,
    /// 长轴半径
    pub major_radius: T,
    /// 短轴半径
    pub minor_radius: T,
    /// 起始角度（弧度）
    pub start_angle: T,
    /// 终止角度（弧度）
    pub end_angle: T,
    /// 法向量（定义椭圆平面）
    pub normal: XYZ<T>,
}

impl<T: FloatScalar> EllipseArc<T> {
    /// 创建新的椭圆弧
    pub fn new(
        center: XYZ<T>,
        major_radius: T,
        minor_radius: T,
        start_angle: T,
        end_angle: T,
        normal: XYZ<T>,
    ) -> Self {
        assert!(major_radius > T::zero(), "长轴半径必须大于 0");
        assert!(minor_radius > T::zero(), "短轴半径必须大于 0");
        assert!(major_radius >= minor_radius, "长轴半径必须大于等于短轴半径");

        Self {
            center,
            major_radius,
            minor_radius,
            start_angle,
            end_angle,
            normal: normal.normalize(),
        }
    }

    /// 创建完整椭圆
    pub fn full_ellipse(center: XYZ<T>, major_radius: T, minor_radius: T, normal: XYZ<T>) -> Self {
        let two_pi = T::from_f32(2.0 * core::f32::consts::PI);
        Self::new(
            center,
            major_radius,
            minor_radius,
            T::zero(),
            two_pi,
            normal,
        )
    }

    /// 在参数 t 处求值
    pub fn evaluate(&self, t: T) -> XYZ<T> {
        let angle = self.start_angle + (self.end_angle - self.start_angle) * t;

        let (u, v) = self.local_frame();

        let x = angle.cos() * self.major_radius;
        let y = angle.sin() * self.minor_radius;

        self.center + u * x + v * y
    }

    /// 计算切向量
    pub fn tangent(&self, t: T) -> XYZ<T> {
        let angle = self.start_angle + (self.end_angle - self.start_angle) * t;
        let (u, v) = self.local_frame();

        let dx = (T::zero() - angle.sin()) * self.major_radius;
        let dy = angle.cos() * self.minor_radius;

        (u * dx + v * dy).normalize()
    }

    /// 计算曲率
    pub fn curvature(&self, t: T) -> T {
        let angle = self.start_angle + (self.end_angle - self.start_angle) * t;
        let a = self.major_radius;
        let b = self.minor_radius;

        let cos_t = angle.cos();
        let sin_t = angle.sin();

        let numerator = a * b;
        let denominator = (a * a * sin_t * sin_t + b * b * cos_t * cos_t).powf(T::from_f32(1.5));

        numerator / denominator
    }

    /// 计算离心率
    pub fn eccentricity(&self) -> T {
        let a = self.major_radius;
        let b = self.minor_radius;
        ((a * a - b * b) / (a * a)).sqrt()
    }

    /// 获取局部坐标系
    fn local_frame(&self) -> (XYZ<T>, XYZ<T>) {
        let up = if self.normal.z.abs() > T::from_f32(0.9) {
            XYZ::new(T::one(), T::zero(), T::zero())
        } else {
            XYZ::new(T::zero(), T::zero(), T::one())
        };

        // 构建右手坐标系
        let v = self.normal.cross(up).normalize();
        let u = v.cross(self.normal).normalize();

        (u, v)
    }
}

mod interval;
pub use interval::frame_interval_bounds;
#[cfg(test)]
mod tests;
