//! 自动微分的规范稀疏梯度。

use alloc::vec::Vec;

/// 一个变量方向的非零导数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DerivativeEntry {
    /// 独立变量索引。
    pub variable: usize,
    /// 对该变量的偏导数。
    pub derivative: f64,
}

/// 按变量索引严格递增排列的稀疏梯度。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SparseGradient {
    entries: Vec<DerivativeEntry>,
}

impl SparseGradient {
    /// 创建零梯度。
    pub fn zero() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// 创建一个独立变量的单位梯度。
    pub fn variable(index: usize) -> Self {
        Self {
            entries: alloc::vec![DerivativeEntry {
                variable: index,
                derivative: 1.0
            }],
        }
    }

    /// 返回规范稀疏条目。
    pub fn entries(&self) -> &[DerivativeEntry] {
        &self.entries
    }

    pub(super) fn scaled(&self, factor: f64) -> Self {
        if factor == 0.0 {
            return Self::zero();
        }
        Self {
            entries: self
                .entries
                .iter()
                .filter_map(|entry| {
                    let derivative = entry.derivative * factor;
                    (derivative != 0.0).then_some(DerivativeEntry {
                        variable: entry.variable,
                        derivative,
                    })
                })
                .collect(),
        }
    }

    // 从a=q*b微分：q'=(a'-q*b')/b。先抵消再逐项除，不能构造b²或1/b。
    pub(super) fn quotient(left: &Self, right: &Self, value: f64, denominator: f64) -> Self {
        Self::linear_combination(left, 1.0, right, -value).divided_by(denominator)
    }

    // 消费已有条目逐项除数，复用分配；不能先形成可能溢出的倒数。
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
        let mut entries = Vec::with_capacity(left.entries.len() + right.entries.len());
        let (mut first, mut second) = (0, 0);
        while first < left.entries.len() || second < right.entries.len() {
            let entry = match (left.entries.get(first), right.entries.get(second)) {
                (Some(left), Some(right)) if left.variable == right.variable => {
                    first += 1;
                    second += 1;
                    DerivativeEntry {
                        variable: left.variable,
                        derivative: left.derivative * left_factor + right.derivative * right_factor,
                    }
                }
                (Some(left), Some(right)) if left.variable < right.variable => {
                    first += 1;
                    DerivativeEntry {
                        variable: left.variable,
                        derivative: left.derivative * left_factor,
                    }
                }
                (Some(_), Some(right)) => {
                    second += 1;
                    DerivativeEntry {
                        variable: right.variable,
                        derivative: right.derivative * right_factor,
                    }
                }
                (Some(left), None) => {
                    first += 1;
                    DerivativeEntry {
                        variable: left.variable,
                        derivative: left.derivative * left_factor,
                    }
                }
                (None, Some(right)) => {
                    second += 1;
                    DerivativeEntry {
                        variable: right.variable,
                        derivative: right.derivative * right_factor,
                    }
                }
                (None, None) => break,
            };
            if entry.derivative != 0.0 {
                entries.push(entry);
            }
        }
        Self { entries }
    }
}
