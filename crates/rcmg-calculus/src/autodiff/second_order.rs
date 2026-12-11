//! 携带稀疏梯度与稀疏对称 Hessian 的二阶 Dual 标量。

use core::ops::{Add, Div, Mul, Neg, Sub};

use super::{SparseGradient, SparseHessian};

/// 用于动态维二阶前向自动微分的 `f64` 标量。
#[derive(Debug, Clone, PartialEq)]
pub struct SecondOrderDual64 {
    value: f64,
    gradient: SparseGradient,
    hessian: SparseHessian,
}

impl SecondOrderDual64 {
    /// 创建不依赖任何变量的常量。
    pub fn constant(value: f64) -> Self {
        Self {
            value,
            gradient: SparseGradient::zero(),
            hessian: SparseHessian::zero(),
        }
    }

    /// 创建指定索引的独立变量。
    pub fn variable(value: f64, index: usize) -> Self {
        Self {
            value,
            gradient: SparseGradient::variable(index),
            hessian: SparseHessian::zero(),
        }
    }

    /// 返回标量值。
    pub fn value(&self) -> f64 {
        self.value
    }

    /// 稳定f64中点；一/二阶来源项均线性取半，不重建数值差分。
    pub fn midpoint(self, other: Self) -> Self {
        Self {
            value: self.value.midpoint(other.value),
            gradient: SparseGradient::linear_combination(&self.gradient, 0.5, &other.gradient, 0.5),
            hessian: SparseHessian::linear_combination(&self.hessian, 0.5, &other.hessian, 0.5),
        }
    }

    /// 当前商分支的周期映射；保留变量模长的一/二阶导数，不跨接缝认证。
    pub fn rem_euclid(self, modulus: Self) -> Self {
        let value = rcmg_traits::DifferentiableScalar::rem_euclid(self.value, modulus.value);
        let quotient = (self.value - value) / modulus.value;
        Self {
            value,
            gradient: SparseGradient::linear_combination(
                &self.gradient,
                1.0,
                &modulus.gradient,
                -quotient,
            ),
            hessian: SparseHessian::linear_combination(
                &self.hessian,
                1.0,
                &modulus.hessian,
                -quotient,
            ),
        }
    }
    /// 返回稀疏梯度。
    pub fn gradient(&self) -> &SparseGradient {
        &self.gradient
    }
    /// 返回稀疏对称 Hessian。
    pub fn hessian(&self) -> &SparseHessian {
        &self.hessian
    }

    /// 正弦函数。
    pub fn sin(self) -> Self {
        let source = self.value;
        let value = libm::sin(source);
        self.unary(value, libm::cos(source), -value)
    }
    /// 余弦函数。
    pub fn cos(self) -> Self {
        let source = self.value;
        let value = libm::cos(source);
        self.unary(value, -libm::sin(source), -value)
    }
    /// 平方根；非法定义域由评估入口报告。
    pub fn sqrt(self) -> Self {
        let source = self.value;
        let value = libm::sqrt(source);
        self.unary(value, 0.5 / value, -0.25 / (source * value))
    }
    /// 双曲正弦。
    pub fn sinh(self) -> Self {
        let source = self.value;
        let value = libm::sinh(source);
        self.unary(value, libm::cosh(source), value)
    }
    /// 双曲余弦。
    pub fn cosh(self) -> Self {
        let source = self.value;
        let value = libm::cosh(source);
        self.unary(value, libm::sinh(source), value)
    }

    /// 二参数反正切 `atan2(self, other)`。
    pub fn atan2(self, other: Self) -> Self {
        let value = libm::atan2(self.value, other.value);
        let scale = super::scalar::atan2_scale(self.value, other.value);
        let (y, x) = (self.value / scale, other.value / scale);
        let dy = self.gradient.divided_by(scale);
        let dx = other.gradient.divided_by(scale);
        let hy = self.hessian.divided_by(scale);
        let hx = other.hessian.divided_by(scale);
        let denominator = y * y + x * x;
        let denominator_squared = denominator * denominator;
        let first_self = x / denominator;
        let first_other = -y / denominator;
        let second_self = -2.0 * y * x / denominator_squared;
        let second_other = 2.0 * y * x / denominator_squared;
        let cross = (y * y - x * x) / denominator_squared;
        let hessian = SparseHessian::binary_chain(
            (&hy, &dy, first_self, second_self),
            (&hx, &dx, first_other, second_other),
            cross,
        );
        let gradient = SparseGradient::linear_combination(&dy, first_self, &dx, first_other);
        Self {
            value,
            gradient,
            hessian,
        }
    }

    fn unary(self, value: f64, first: f64, second: f64) -> Self {
        let hessian = SparseHessian::unary(&self.hessian, &self.gradient, first, second);
        let gradient = self.gradient.scaled(first);
        Self {
            value,
            gradient,
            hessian,
        }
    }

    /// 应用乘积法则。独立于运算符实现，供乘法与除法复用同一数值路径。
    fn product(self, right: Self) -> Self {
        let hessian = SparseHessian::product(
            &self.hessian,
            &self.gradient,
            self.value,
            &right.hessian,
            &right.gradient,
            right.value,
        );
        let gradient = SparseGradient::linear_combination(
            &self.gradient,
            right.value,
            &right.gradient,
            self.value,
        );
        Self {
            value: self.value * right.value,
            gradient,
            hessian,
        }
    }
}

impl From<f64> for SecondOrderDual64 {
    fn from(value: f64) -> Self {
        Self::constant(value)
    }
}

impl Add for SecondOrderDual64 {
    type Output = Self;
    fn add(self, right: Self) -> Self::Output {
        Self {
            value: self.value + right.value,
            gradient: SparseGradient::linear_combination(&self.gradient, 1.0, &right.gradient, 1.0),
            hessian: SparseHessian::linear_combination(&self.hessian, 1.0, &right.hessian, 1.0),
        }
    }
}

impl Sub for SecondOrderDual64 {
    type Output = Self;
    fn sub(self, right: Self) -> Self::Output {
        Self {
            value: self.value - right.value,
            gradient: SparseGradient::linear_combination(
                &self.gradient,
                1.0,
                &right.gradient,
                -1.0,
            ),
            hessian: SparseHessian::linear_combination(&self.hessian, 1.0, &right.hessian, -1.0),
        }
    }
}

impl Mul for SecondOrderDual64 {
    type Output = Self;
    fn mul(self, right: Self) -> Self::Output {
        self.product(right)
    }
}

impl Div for SecondOrderDual64 {
    type Output = Self;
    fn div(self, right: Self) -> Self::Output {
        let value = self.value / right.value;
        let gradient =
            SparseGradient::quotient(&self.gradient, &right.gradient, value, right.value);
        let hessian = SparseHessian::quotient(
            &self.hessian,
            &right.hessian,
            &gradient,
            &right.gradient,
            value,
            right.value,
        );
        Self {
            value,
            gradient,
            hessian,
        }
    }
}

impl Neg for SecondOrderDual64 {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            value: -self.value,
            gradient: self.gradient.scaled(-1.0),
            hessian: SparseHessian::linear_combination(
                &self.hessian,
                -1.0,
                &SparseHessian::zero(),
                0.0,
            ),
        }
    }
}
