//! 无舍入误差的 `f64` 浮点展开式算术。

use alloc::{vec, vec::Vec};

/// 按绝对值递增保存的非重叠浮点展开式。
#[derive(Debug, Clone, PartialEq)]
pub struct Expansion64 {
    components: Vec<f64>,
}

impl Expansion64 {
    /// 从一个有限标量创建展开式。
    pub fn scalar(value: f64) -> Self {
        if value == 0.0 {
            Self {
                components: Vec::new(),
            }
        } else {
            Self {
                components: vec![value],
            }
        }
    }
    /// 精确表示两个浮点数的差。
    pub fn difference(left: f64, right: f64) -> Self {
        let (head, tail) = two_diff(left, right);
        Self::from_pair(tail, head)
    }
    /// 精确展开式加法。
    pub fn add(&self, other: &Self) -> Self {
        let mut result = self.clone();
        for value in &other.components {
            result.grow_in_place(*value);
        }
        result
    }
    /// 精确展开式减法。
    pub fn sub(&self, other: &Self) -> Self {
        let mut result = self.clone();
        for value in &other.components {
            result.grow_in_place(-*value);
        }
        result
    }
    /// 精确展开式乘法。
    pub fn mul(&self, other: &Self) -> Self {
        let mut result = Self::scalar(0.0);
        for value in &other.components {
            let scaled = self.scale(*value);
            for &component in &scaled.components {
                result.grow_in_place(component);
            }
        }
        result
    }
    /// 精确平方。
    pub fn square(&self) -> Self {
        self.mul(self)
    }
    /// 返回用于诊断的近似值，不应用其符号替代 `sign`。
    pub fn estimate(&self) -> f64 {
        self.components.iter().sum()
    }
    /// 返回精确符号：负数为 -1，零为 0，正数为 1。
    pub fn sign(&self) -> i8 {
        self.components
            .iter()
            .rev()
            .find(|value| **value != 0.0)
            .map_or(0, |value| if *value > 0.0 { 1 } else { -1 })
    }
    /// 只读访问底层分量，用于认证算法和诊断。
    pub fn components(&self) -> &[f64] {
        &self.components
    }
    fn from_pair(low: f64, high: f64) -> Self {
        let mut components = Vec::with_capacity(2);
        if low != 0.0 {
            components.push(low);
        }
        if high != 0.0 {
            components.push(high);
        }
        Self { components }
    }
    fn grow_in_place(&mut self, value: f64) {
        // 每个输入至多产生一个已消去零的输出，write<=read，不覆盖尚未读取分量。
        // 只复用同一Vec容量；TwoSum顺序、零表示及无限分量长度合同保持原样。
        let mut write = 0;
        let mut accumulator = value;
        for read in 0..self.components.len() {
            let (sum, error) = two_sum(accumulator, self.components[read]);
            if error != 0.0 {
                self.components[write] = error;
                write += 1;
            }
            accumulator = sum;
        }
        self.components.truncate(write);
        if accumulator != 0.0 || self.components.is_empty() {
            self.components.push(accumulator);
        }
    }
    fn scale(&self, value: f64) -> Self {
        let mut result = Self {
            components: Vec::with_capacity(self.components.len()),
        };
        for component in &self.components {
            let (product, error) = two_product(*component, value);
            result.grow_in_place(error);
            result.grow_in_place(product);
        }
        result
    }
}

/// 用展开式 Laplace 展开计算小型方阵的精确行列式。
///
/// 此接口面向 2×2 至 5×5 几何谓词，不替代大型矩阵分解。
pub fn expansion_determinant(matrix: &[Vec<Expansion64>]) -> Expansion64 {
    let size = matrix.len();
    if size == 0 {
        return Expansion64::scalar(1.0);
    }
    if matrix.iter().any(|row| row.len() != size) {
        return Expansion64::scalar(f64::NAN);
    }
    if size == 1 {
        return matrix[0][0].clone();
    }
    let mut result = Expansion64::scalar(0.0);
    for column in 0..size {
        let minor = (1..size)
            .map(|row| {
                (0..size)
                    .filter(|candidate| *candidate != column)
                    .map(|candidate| matrix[row][candidate].clone())
                    .collect()
            })
            .collect::<Vec<Vec<_>>>();
        let term = matrix[0][column].mul(&expansion_determinant(&minor));
        result = if column % 2 == 0 {
            result.add(&term)
        } else {
            result.sub(&term)
        };
    }
    result
}

fn two_sum(left: f64, right: f64) -> (f64, f64) {
    let sum = left + right;
    let right_virtual = sum - left;
    let left_virtual = sum - right_virtual;
    let right_roundoff = right - right_virtual;
    let left_roundoff = left - left_virtual;
    (sum, left_roundoff + right_roundoff)
}
fn two_diff(left: f64, right: f64) -> (f64, f64) {
    let difference = left - right;
    let right_virtual = left - difference;
    let left_virtual = difference + right_virtual;
    let right_roundoff = right_virtual - right;
    let left_roundoff = left - left_virtual;
    (difference, left_roundoff + right_roundoff)
}
fn two_product(left: f64, right: f64) -> (f64, f64) {
    const SPLITTER: f64 = 134_217_729.0;
    let product = left * right;
    let left_split = SPLITTER * left;
    let left_high = left_split - (left_split - left);
    let left_low = left - left_high;
    let right_split = SPLITTER * right;
    let right_high = right_split - (right_split - right);
    let right_low = right - right_high;
    let error =
        ((left_high * right_high - product) + left_high * right_low + left_low * right_high)
            + left_low * right_low;
    (product, error)
}
