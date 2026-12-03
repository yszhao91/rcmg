//! B 样条曲线模块
//!
//! 提供 B 样条曲线的实现，支持任意阶数和节点向量。

use alloc::vec::Vec;

use rcmg_core::XYZ;

/// B 样条曲线
///
/// B 样条曲线由控制点、节点向量和阶数定义。
///
/// # 示例
///
/// ```
/// use rcmg_curve::BSpline;
/// use rcmg_core::XYZ;
///
/// let control_points = vec![
///     XYZ::new(0.0, 0.0, 0.0),
///     XYZ::new(1.0, 2.0, 0.0),
///     XYZ::new(3.0, 3.0, 0.0),
///     XYZ::new(4.0, 0.0, 0.0),
/// ];
/// let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
/// let degree = 3;
///
/// let bspline = BSpline::new(control_points, knots, degree);
/// let point = bspline.evaluate(0.5);
/// ```
#[derive(Debug, Clone)]
pub struct BSpline {
    control_points: Vec<XYZ<f32>>,
    knots: Vec<f32>,
    degree: usize,
}

impl BSpline {
    /// 创建新的 B 样条曲线
    ///
    /// # 参数
    ///
    /// - `control_points`: 控制点数组
    /// - `knots`: 节点向量（长度必须等于 n + p + 1，其中 n 是控制点数，p 是阶数）
    /// - `degree`: 曲线阶数
    ///
    /// # Panics
    ///
    /// 如果节点向量长度不正确，会 panic
    pub fn new(control_points: Vec<XYZ<f32>>, knots: Vec<f32>, degree: usize) -> Self {
        let n = control_points.len();
        let expected_knots = n + degree + 1;

        assert_eq!(
            knots.len(),
            expected_knots,
            "节点向量长度必须等于 n + p + 1 (n={}, p={}, expected={})",
            n,
            degree,
            expected_knots
        );

        Self {
            control_points,
            knots,
            degree,
        }
    }

    /// 创建均匀 B 样条曲线
    ///
    /// 节点向量均匀分布在 [0, 1] 区间
    pub fn uniform(control_points: Vec<XYZ<f32>>, degree: usize) -> Self {
        let n = control_points.len();
        let m = n + degree + 1;

        let mut knots = Vec::with_capacity(m);
        for i in 0..m {
            knots.push(i as f32 / (m - 1) as f32);
        }

        Self::new(control_points, knots, degree)
    }

    /// 创建开放均匀 B 样条曲线
    ///
    /// 首尾节点重复度为 p+1，中间节点均匀分布
    pub fn open_uniform(control_points: Vec<XYZ<f32>>, degree: usize) -> Self {
        let n = control_points.len();
        assert!(n > degree, "控制点数量必须大于阶数");
        let m = n + degree + 1;

        let mut knots = Vec::with_capacity(m);

        // 首部重复 p+1 次
        knots.extend(core::iter::repeat_n(0.0, degree + 1));

        // 中间均匀分布
        let interior_knots = n - degree - 1;
        for i in 1..=interior_knots {
            knots.push(i as f32 / (interior_knots + 1) as f32);
        }

        // 尾部重复 p+1 次
        knots.extend(core::iter::repeat_n(1.0, degree + 1));

        Self::new(control_points, knots, degree)
    }

    /// 使用 Cox-de Boor 递归算法求值
    ///
    /// # 参数
    ///
    /// - `t`: 参数值，通常在 `[knots[p], knots[n]]` 范围内
    pub fn evaluate(&self, t: f32) -> XYZ<f32> {
        let n = self.control_points.len();
        let p = self.degree;

        // 找到 t 所在的节点区间
        let span = self.find_span(t);

        // 计算基函数值
        let basis = self.basis_functions(span, t);

        // 计算曲线点
        let mut point = XYZ::ZERO;
        for (i, &b) in basis.iter().enumerate().take(p + 1) {
            let index = span - p + i;
            if index < n {
                point += self.control_points[index] * b;
            }
        }

        point
    }

    /// 计算曲线导数
    ///
    /// # 参数
    ///
    /// - `t`: 参数值
    /// - `order`: 导数阶数（1 表示一阶导数）
    pub fn derivative(&self, t: f32, order: usize) -> XYZ<f32> {
        if order == 0 {
            return self.evaluate(t);
        }

        let p = self.degree;

        if order > p {
            return XYZ::ZERO;
        }

        crate::nurbs::polynomial_derivative(&self.control_points, &self.knots, p, t, order)
    }

    fn find_span(&self, t: f32) -> usize {
        crate::spline_basis::knot_span(self.control_points.len(), self.degree, &self.knots, t)
    }

    fn basis_functions(&self, span: usize, t: f32) -> Vec<f32> {
        crate::spline_basis::local_basis(span, self.degree, &self.knots, t)
    }

    /// 获取控制点
    pub fn control_points(&self) -> &[XYZ<f32>] {
        &self.control_points
    }

    /// 获取节点向量
    pub fn knots(&self) -> &[f32] {
        &self.knots
    }

    /// 获取阶数
    pub fn degree(&self) -> usize {
        self.degree
    }
}

#[cfg(test)]
mod tests;
