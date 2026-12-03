//! 贝塞尔曲线模块
//!
//! 提供 2 次和 3 次贝塞尔曲线的定义与求值。
//!
//! ## 数学定义
//!
//! ### 2 次贝塞尔曲线
//!
//! ```text
//! B(t) = (1-t)²P₀ + 2(1-t)tP₁ + t²P₂
//! ```
//!
//! ### 3 次贝塞尔曲线
//!
//! ```text
//! B(t) = (1-t)³P₀ + 3(1-t)²tP₁ + 3(1-t)t²P₂ + t³P₃
//! ```

use rcmg_core::XYZ;

mod interval;
mod monotone;
mod subdivision;
pub use interval::{MAX_INTERVAL_CONTROL_POINTS, interval_control_bounds};
pub use monotone::monotone_coordinate;
pub use subdivision::{BezierSplitError, split_control_polygon_into};

/// 2 次贝塞尔曲线
///
/// # 示例
///
/// ```
/// use rcmg_curve::bezier::QuadraticBezier;
/// use rcmg_core::XYZ;
///
/// let curve = QuadraticBezier::new(
///     XYZ::new(0.0, 0.0, 0.0),
///     XYZ::new(1.0, 2.0, 0.0),
///     XYZ::new(2.0, 0.0, 0.0),
/// );
///
/// let start = curve.evaluate(0.0);
/// let end = curve.evaluate(1.0);
/// assert_eq!(start, curve.p0);
/// assert_eq!(end, curve.p2);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadraticBezier {
    /// 起点
    pub p0: XYZ<f32>,
    /// 控制点
    pub p1: XYZ<f32>,
    /// 终点
    pub p2: XYZ<f32>,
}

impl QuadraticBezier {
    /// 创建 2 次贝塞尔曲线
    #[inline]
    pub fn new(p0: XYZ<f32>, p1: XYZ<f32>, p2: XYZ<f32>) -> Self {
        Self { p0, p1, p2 }
    }

    /// 求值（De Casteljau 算法）
    ///
    /// # 参数
    ///
    /// - `t`: 参数值，范围 [0, 1]
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_curve::bezier::QuadraticBezier;
    /// use rcmg_core::XYZ;
    ///
    /// let curve = QuadraticBezier::new(
    ///     XYZ::ZERO,
    ///     XYZ::new(1.0, 1.0, 0.0),
    ///     XYZ::new(2.0, 0.0, 0.0),
    /// );
    ///
    /// let mid = curve.evaluate(0.5);
    /// assert!((mid.x - 1.0).abs() < 1e-5);
    /// ```
    pub fn evaluate(&self, t: f32) -> XYZ<f32> {
        let t = t.clamp(0.0, 1.0);
        let one_minus_t = 1.0 - t;

        // B(t) = (1-t)²P₀ + 2(1-t)tP₁ + t²P₂
        self.p0 * (one_minus_t * one_minus_t)
            + self.p1 * (2.0 * one_minus_t * t)
            + self.p2 * (t * t)
    }

    /// 求导数（切线方向）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_curve::bezier::QuadraticBezier;
    /// use rcmg_core::XYZ;
    ///
    /// let curve = QuadraticBezier::new(
    ///     XYZ::ZERO,
    ///     XYZ::new(1.0, 1.0, 0.0),
    ///     XYZ::new(2.0, 0.0, 0.0),
    /// );
    ///
    /// let tangent = curve.derivative(0.5);
    /// assert!(tangent.length() > 0.0);
    /// ```
    pub fn derivative(&self, t: f32) -> XYZ<f32> {
        let t = t.clamp(0.0, 1.0);

        // B'(t) = 2(1-t)(P₁-P₀) + 2t(P₂-P₁)
        (self.p1 - self.p0) * (2.0 * (1.0 - t)) + (self.p2 - self.p1) * (2.0 * t)
    }

    /// 分割曲线
    ///
    /// 在参数 t 处将曲线分割为两段
    pub fn split(&self, t: f32) -> (QuadraticBezier, QuadraticBezier) {
        let t = t.clamp(0.0, 1.0);
        let (left, right) =
            subdivision::fixed_split([self.p0, self.p1, self.p2], |a, b| a + (b - a) * t);
        (
            Self::new(left[0], left[1], left[2]),
            Self::new(right[0], right[1], right[2]),
        )
    }
}

/// 3 次贝塞尔曲线
///
/// # 示例
///
/// ```
/// use rcmg_curve::bezier::CubicBezier;
/// use rcmg_core::XYZ;
///
/// let curve = CubicBezier::new(
///     XYZ::ZERO,
///     XYZ::new(1.0, 2.0, 0.0),
///     XYZ::new(2.0, 2.0, 0.0),
///     XYZ::new(3.0, 0.0, 0.0),
/// );
///
/// let start = curve.evaluate(0.0);
/// let end = curve.evaluate(1.0);
/// assert_eq!(start, curve.p0);
/// assert_eq!(end, curve.p3);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    /// 起点
    pub p0: XYZ<f32>,
    /// 第一个控制点
    pub p1: XYZ<f32>,
    /// 第二个控制点
    pub p2: XYZ<f32>,
    /// 终点
    pub p3: XYZ<f32>,
}

impl CubicBezier {
    /// 创建 3 次贝塞尔曲线
    #[inline]
    pub fn new(p0: XYZ<f32>, p1: XYZ<f32>, p2: XYZ<f32>, p3: XYZ<f32>) -> Self {
        Self { p0, p1, p2, p3 }
    }

    /// 求值（De Casteljau 算法）
    ///
    /// # 参数
    ///
    /// - `t`: 参数值，范围 [0, 1]
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_curve::bezier::CubicBezier;
    /// use rcmg_core::XYZ;
    ///
    /// let curve = CubicBezier::new(
    ///     XYZ::ZERO,
    ///     XYZ::new(1.0, 1.0, 0.0),
    ///     XYZ::new(2.0, 1.0, 0.0),
    ///     XYZ::new(3.0, 0.0, 0.0),
    /// );
    ///
    /// let mid = curve.evaluate(0.5);
    /// assert!((mid.x - 1.5).abs() < 1e-5);
    /// ```
    pub fn evaluate(&self, t: f32) -> XYZ<f32> {
        let t = t.clamp(0.0, 1.0);
        let one_minus_t = 1.0 - t;

        // B(t) = (1-t)³P₀ + 3(1-t)²tP₁ + 3(1-t)t²P₂ + t³P₃
        self.p0 * (one_minus_t * one_minus_t * one_minus_t)
            + self.p1 * (3.0 * one_minus_t * one_minus_t * t)
            + self.p2 * (3.0 * one_minus_t * t * t)
            + self.p3 * (t * t * t)
    }

    /// 求导数（切线方向）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_curve::bezier::CubicBezier;
    /// use rcmg_core::XYZ;
    ///
    /// let curve = CubicBezier::new(
    ///     XYZ::ZERO,
    ///     XYZ::new(1.0, 1.0, 0.0),
    ///     XYZ::new(2.0, 1.0, 0.0),
    ///     XYZ::new(3.0, 0.0, 0.0),
    /// );
    ///
    /// let tangent = curve.derivative(0.5);
    /// assert!(tangent.length() > 0.0);
    /// ```
    pub fn derivative(&self, t: f32) -> XYZ<f32> {
        let t = t.clamp(0.0, 1.0);
        let one_minus_t = 1.0 - t;

        // B'(t) = 3(1-t)²(P₁-P₀) + 6(1-t)t(P₂-P₁) + 3t²(P₃-P₂)
        (self.p1 - self.p0) * (3.0 * one_minus_t * one_minus_t)
            + (self.p2 - self.p1) * (6.0 * one_minus_t * t)
            + (self.p3 - self.p2) * (3.0 * t * t)
    }

    /// 分割曲线
    ///
    /// 在参数 t 处将曲线分割为两段
    pub fn split(&self, t: f32) -> (CubicBezier, CubicBezier) {
        let t = t.clamp(0.0, 1.0);
        let (left, right) =
            subdivision::fixed_split([self.p0, self.p1, self.p2, self.p3], |a, b| a + (b - a) * t);
        (
            Self::new(left[0], left[1], left[2], left[3]),
            Self::new(right[0], right[1], right[2], right[3]),
        )
    }

    /// 计算弧长（数值积分近似）
    ///
    /// # 参数
    ///
    /// - `steps`: 积分步数（越大越精确）
    pub fn arc_length(&self, steps: usize) -> f32 {
        let mut length = 0.0;
        let dt = 1.0 / steps as f32;

        for i in 0..steps {
            let t = i as f32 * dt;
            let derivative = self.derivative(t);
            length += derivative.length() * dt;
        }

        length
    }
}

#[cfg(test)]
mod tests;
