//! 对称 Hessian 的规范稀疏上三角存储。

use alloc::{collections::BTreeMap, vec::Vec};

use super::SparseGradient;

/// Hessian 上三角中的一个非零二阶偏导。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HessianEntry {
    /// 第一变量索引，始终不大于 `column`。
    pub row: usize,
    /// 第二变量索引。
    pub column: usize,
    /// 二阶偏导值。
    pub derivative: f64,
}

/// 按 `(row, column)` 严格递增的稀疏对称 Hessian。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SparseHessian {
    entries: Vec<HessianEntry>,
}

impl SparseHessian {
    /// 创建零 Hessian。
    pub fn zero() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// 返回规范上三角条目。
    pub fn entries(&self) -> &[HessianEntry] {
        &self.entries
    }

    // 正常量归一化只移动现有Vec，保规范稀疏身份，不经倒数平方/立方。
    pub(super) fn divided_by(mut self, denominator: f64) -> Self {
        for entry in &mut self.entries {
            entry.derivative /= denominator;
        }
        self.entries.retain(|entry| entry.derivative != 0.0);
        self
    }

    pub(super) fn linear_combination(
        left: &Self,
        left_factor: f64,
        right: &Self,
        right_factor: f64,
    ) -> Self {
        let mut terms = BTreeMap::new();
        add_hessian(&mut terms, left, left_factor);
        add_hessian(&mut terms, right, right_factor);
        from_terms(terms)
    }

    pub(super) fn unary(
        source: &Self,
        gradient: &SparseGradient,
        first_derivative: f64,
        second_derivative: f64,
    ) -> Self {
        let mut terms = BTreeMap::new();
        add_hessian(&mut terms, source, first_derivative);
        add_outer(&mut terms, gradient, second_derivative);
        from_terms(terms)
    }

    // a=q*b二阶微分；先完成稀疏抵消，再逐项除b，不使用倒数的平方/立方。
    pub(super) fn quotient(
        left: &Self,
        right: &Self,
        quotient_gradient: &SparseGradient,
        denominator_gradient: &SparseGradient,
        value: f64,
        denominator: f64,
    ) -> Self {
        let mut terms = BTreeMap::new();
        add_hessian(&mut terms, left, 1.0);
        add_hessian(&mut terms, right, -value);
        add_cross(&mut terms, quotient_gradient, denominator_gradient, -1.0);
        for derivative in terms.values_mut() {
            *derivative /= denominator;
        }
        from_terms(terms)
    }

    pub(super) fn product(
        left: &Self,
        left_gradient: &SparseGradient,
        left_value: f64,
        right: &Self,
        right_gradient: &SparseGradient,
        right_value: f64,
    ) -> Self {
        let mut terms = BTreeMap::new();
        add_hessian(&mut terms, left, right_value);
        add_hessian(&mut terms, right, left_value);
        add_cross(&mut terms, left_gradient, right_gradient, 1.0);
        from_terms(terms)
    }

    pub(super) fn binary_chain(
        left: (&Self, &SparseGradient, f64, f64),
        right: (&Self, &SparseGradient, f64, f64),
        cross_derivative: f64,
    ) -> Self {
        let mut terms = BTreeMap::new();
        add_hessian(&mut terms, left.0, left.2);
        add_hessian(&mut terms, right.0, right.2);
        add_outer(&mut terms, left.1, left.3);
        add_outer(&mut terms, right.1, right.3);
        add_cross(&mut terms, left.1, right.1, cross_derivative);
        from_terms(terms)
    }
}

fn add_hessian(terms: &mut BTreeMap<(usize, usize), f64>, source: &SparseHessian, factor: f64) {
    for entry in source.entries() {
        *terms.entry((entry.row, entry.column)).or_default() += factor * entry.derivative;
    }
}

fn add_outer(terms: &mut BTreeMap<(usize, usize), f64>, gradient: &SparseGradient, factor: f64) {
    for (left_index, left) in gradient.entries().iter().enumerate() {
        for right in gradient.entries().iter().skip(left_index) {
            *terms.entry((left.variable, right.variable)).or_default() +=
                factor * left.derivative * right.derivative;
        }
    }
}

fn add_cross(
    terms: &mut BTreeMap<(usize, usize), f64>,
    left: &SparseGradient,
    right: &SparseGradient,
    factor: f64,
) {
    for first in left.entries() {
        for second in right.entries() {
            let key = (
                first.variable.min(second.variable),
                first.variable.max(second.variable),
            );
            let symmetry = if first.variable == second.variable {
                2.0
            } else {
                1.0
            };
            *terms.entry(key).or_default() +=
                factor * symmetry * first.derivative * second.derivative;
        }
    }
}

fn from_terms(terms: BTreeMap<(usize, usize), f64>) -> SparseHessian {
    SparseHessian {
        entries: terms
            .into_iter()
            .filter_map(|((row, column), derivative)| {
                (derivative != 0.0).then_some(HessianEntry {
                    row,
                    column,
                    derivative,
                })
            })
            .collect(),
    }
}
