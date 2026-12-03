//! NURBS 曲线模块
//!
//! 提供非均匀有理 B 样条（NURBS）曲线的实现。
//!
//! ## 数学定义
//!
//! NURBS 曲线定义为：
//!
//! ```text
//! C(u) = Σ(Nᵢ,ₚ(u) * wᵢ * Pᵢ) / Σ(Nᵢ,ₚ(u) * wᵢ)
//! ```
//!
//! 其中：
//! - Nᵢ,ₚ(u) 是 B 样条基函数
//! - wᵢ 是权重
//! - Pᵢ 是控制点

#![allow(clippy::assign_op_pattern)]

mod derivative;
mod interval;
pub(crate) use derivative::polynomial as polynomial_derivative;
pub use interval::{interval_control_bounds, interval_evaluation_bounds};

use alloc::vec;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// NURBS 曲线
///
/// 非均匀有理 B 样条曲线，是 B 样条曲线的推广，支持权重。
///
/// # 示例
///
/// ```
/// use rcmg_curve::NurbsCurve;
/// use rcmg_core::XYZ;
///
/// let control_points = vec![
///     XYZ::new(0.0, 0.0, 0.0),
///     XYZ::new(1.0, 2.0, 0.0),
///     XYZ::new(3.0, 3.0, 0.0),
///     XYZ::new(4.0, 0.0, 0.0),
/// ];
/// let weights = vec![1.0, 2.0, 1.0, 1.0];
/// let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
/// let degree = 3;
///
/// let nurbs = NurbsCurve::new(control_points, weights, knots, degree);
/// let point = nurbs.evaluate(0.5);
/// ```
#[derive(Debug, Clone)]
pub struct NurbsCurve<T: FloatScalar> {
    control_points: Vec<XYZ<T>>,
    weights: Vec<T>,
    knots: Vec<T>,
    degree: usize,
}

impl<T: FloatScalar> NurbsCurve<T> {
    /// 保持参数化结构不变，对全部控制点应用仿射变换。
    pub fn transformed<F>(&self, transform: F) -> Self
    where
        F: Fn(XYZ<T>) -> XYZ<T>,
    {
        Self {
            control_points: self
                .control_points
                .iter()
                .map(|point| transform(*point))
                .collect(),
            weights: self.weights.clone(),
            knots: self.knots.clone(),
            degree: self.degree,
        }
    }

    /// 保持节点、次数和权重不变，返回控制点整体平移后的精确曲线。
    pub fn translated(&self, offset: XYZ<T>) -> Self {
        Self {
            control_points: self
                .control_points
                .iter()
                .map(|point| *point + offset)
                .collect(),
            weights: self.weights.clone(),
            knots: self.knots.clone(),
            degree: self.degree,
        }
    }

    /// 创建新的 NURBS 曲线
    ///
    /// # 参数
    ///
    /// - `control_points`: 控制点数组
    /// - `weights`: 权重数组（长度必须等于控制点数）
    /// - `knots`: 节点向量（长度必须等于 n + p + 1）
    /// - `degree`: 曲线阶数
    ///
    /// # Panics
    ///
    /// 如果参数不满足约束条件，会 panic
    pub fn new(control_points: Vec<XYZ<T>>, weights: Vec<T>, knots: Vec<T>, degree: usize) -> Self {
        let n = control_points.len();
        assert_eq!(weights.len(), n, "权重数量必须等于控制点数量");
        assert_eq!(
            knots.len(),
            n + degree + 1,
            "节点向量长度必须等于 n + p + 1"
        );
        assert!(degree > 0, "阶数必须大于 0");
        assert!(n > degree, "控制点数量必须大于阶数");

        Self {
            control_points,
            weights,
            knots,
            degree,
        }
    }

    /// 创建均匀 NURBS 曲线（所有权重为 1）
    pub fn uniform(control_points: Vec<XYZ<T>>, knots: Vec<T>, degree: usize) -> Self {
        let n = control_points.len();
        let weights = vec![T::one(); n];
        Self::new(control_points, weights, knots, degree)
    }

    /// 在参数 t 处求值
    ///
    /// # 参数
    ///
    /// - `t`: 参数值，范围 [knots[p], knots[n]]
    ///
    /// 齐次权重统一缩放不改变结果；权重分母必须非零，极点不回退为控制点。
    pub fn evaluate(&self, t: T) -> XYZ<T> {
        let span =
            crate::spline_basis::knot_span(self.control_points.len(), self.degree, &self.knots, t);
        let basis = crate::spline_basis::local_basis(span, self.degree, &self.knots, t);
        let first = span - self.degree;
        let scale = self.weights[first..=span]
            .iter()
            .fold(T::zero(), |m, &w| m.max(w.abs()));
        let mut numerator = XYZ::new(T::zero(), T::zero(), T::zero());
        let mut denominator = T::zero();
        for (local, value) in basis.into_iter().enumerate() {
            let index = first + local;
            let weighted_basis = value * (self.weights[index] / scale);
            numerator = numerator + self.control_points[index] * weighted_basis;
            denominator = denominator + weighted_basis;
        }
        numerator / denominator
    }

    /// 计算 k 阶导数
    ///
    /// # 参数
    ///
    /// - `t`: 参数值
    /// - `order`: 导数阶数（1 表示一阶导数，2 表示二阶导数）
    ///
    /// 有理商允许高于次数的导数；计算次数由调用方指定的阶数控制，
    /// 齐次导数只计算到次数，商法则仅保留最近的 `degree+1` 阶。
    pub fn derivative(&self, t: T, order: usize) -> XYZ<T> {
        assert!(order > 0, "导数阶数必须大于 0");
        derivative::evaluate(self, t, order)
    }

    /// 返回参数域端点的单侧正则切向导数。
    ///
    /// 重复端点控制点可使一阶导数为零，但曲线仍有由最低非零高阶导数确定的单侧切线。
    pub fn regular_tangent_derivative(&self, t: T) -> XYZ<T> {
        derivative::regular_tangent(self, t)
    }

    /// 计算切向量（归一化的一阶导数）
    pub fn tangent(&self, t: T) -> XYZ<T> {
        let deriv = self.derivative(t, 1);
        deriv.normalize()
    }

    /// 计算法向量
    pub fn normal(&self, t: T) -> XYZ<T> {
        let d1 = self.derivative(t, 1);
        let d2 = self.derivative(t, 2);
        let cross = d1.cross(d2);
        cross.normalize()
    }

    /// 计算曲率
    pub fn curvature(&self, t: T) -> T {
        let d1 = self.derivative(t, 1);
        let d2 = self.derivative(t, 2);
        let cross = d1.cross(d2);
        let numerator = cross.length();
        let denominator = d1.length().powi(3);
        numerator / denominator
    }

    /// 获取参数范围
    pub fn parameter_range(&self) -> (T, T) {
        let p = self.degree;
        let n = self.control_points.len();
        (self.knots[p], self.knots[n])
    }

    /// 获取控制点
    pub fn control_points(&self) -> &[XYZ<T>] {
        &self.control_points
    }

    /// 获取权重
    pub fn weights(&self) -> &[T] {
        &self.weights
    }

    /// 获取节点向量
    pub fn knots(&self) -> &[T] {
        &self.knots
    }

    /// 获取阶数
    pub fn degree(&self) -> usize {
        self.degree
    }
}

#[cfg(test)]
mod tests;
