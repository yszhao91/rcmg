//! 携带稀疏一阶导数的 Dual 标量。

use core::ops::{Add, Div, Mul, Neg, Sub};

use super::SparseGradient;

/// 用于动态维前向自动微分的 `f64` Dual 标量。
#[derive(Debug, Clone, PartialEq)]
pub struct Dual64 {
    value: f64,
    gradient: SparseGradient,
}

impl Dual64 {
    /// 创建不依赖任何变量的常量。
    pub fn constant(value: f64) -> Self {
        Self {
            value,
            gradient: SparseGradient::zero(),
        }
    }

    /// 创建指定索引的独立变量。
    pub fn variable(value: f64, index: usize) -> Self {
        Self {
            value,
            gradient: SparseGradient::variable(index),
        }
    }

    /// 返回标量值。
    pub fn value(&self) -> f64 {
        self.value
    }

    /// 与原f64中点同值，两个来源梯度各取一半。
    pub fn midpoint(self, other: Self) -> Self {
        Self {
            value: self.value.midpoint(other.value),
            gradient: SparseGradient::linear_combination(&self.gradient, 0.5, &other.gradient, 0.5),
        }
    }

    /// 欧几里得余数的当前商分支；不认证接缝可微性，非法数值由求值入口拒绝。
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
        }
    }

    /// 返回稀疏梯度。
    pub fn gradient(&self) -> &SparseGradient {
        &self.gradient
    }

    /// 正弦函数。
    pub fn sin(self) -> Self {
        Self {
            value: libm::sin(self.value),
            gradient: self.gradient.scaled(libm::cos(self.value)),
        }
    }

    /// 余弦函数。
    pub fn cos(self) -> Self {
        Self {
            value: libm::cos(self.value),
            gradient: self.gradient.scaled(-libm::sin(self.value)),
        }
    }

    /// 正切函数。
    pub fn tan(self) -> Self {
        let value = libm::tan(self.value);
        Self {
            value,
            gradient: self.gradient.scaled(1.0 + value * value),
        }
    }

    /// 自然指数函数。
    pub fn exp(self) -> Self {
        let value = libm::exp(self.value);
        Self {
            value,
            gradient: self.gradient.scaled(value),
        }
    }

    /// 双曲正弦函数。
    pub fn sinh(self) -> Self {
        Self {
            value: libm::sinh(self.value),
            gradient: self.gradient.scaled(libm::cosh(self.value)),
        }
    }

    /// 双曲余弦函数。
    pub fn cosh(self) -> Self {
        Self {
            value: libm::cosh(self.value),
            gradient: self.gradient.scaled(libm::sinh(self.value)),
        }
    }

    /// 自然对数函数；非法定义域会产生 NaN，并由评估入口报告。
    pub fn ln(self) -> Self {
        Self {
            value: libm::log(self.value),
            gradient: self.gradient.scaled(1.0 / self.value),
        }
    }

    /// 平方根；非法定义域会产生 NaN，并由评估入口报告。
    pub fn sqrt(self) -> Self {
        let value = libm::sqrt(self.value);
        Self {
            value,
            gradient: self.gradient.scaled(0.5 / value),
        }
    }

    /// 任意实数幂。
    pub fn powf(self, exponent: f64) -> Self {
        let value = libm::pow(self.value, exponent);
        Self {
            value,
            gradient: self
                .gradient
                .scaled(exponent * libm::pow(self.value, exponent - 1.0)),
        }
    }

    /// 二参数反正切 `atan2(self, other)`。
    pub fn atan2(self, other: Self) -> Self {
        let value = libm::atan2(self.value, other.value);
        let scale = super::scalar::atan2_scale(self.value, other.value);
        let (y, x) = (self.value / scale, other.value / scale);
        // 先缩放完整梯度，不能先将角度偏导缩成零再乘上游大导数。
        let dy = self.gradient.divided_by(scale);
        let dx = other.gradient.divided_by(scale);
        let denominator = y * y + x * x;
        let gradient =
            SparseGradient::linear_combination(&dy, x / denominator, &dx, -y / denominator);
        Self { value, gradient }
    }
}

impl From<f64> for Dual64 {
    fn from(value: f64) -> Self {
        Self::constant(value)
    }
}

impl Add for Dual64 {
    type Output = Self;
    fn add(self, right: Self) -> Self::Output {
        Self {
            value: self.value + right.value,
            gradient: SparseGradient::linear_combination(&self.gradient, 1.0, &right.gradient, 1.0),
        }
    }
}

impl Sub for Dual64 {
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
        }
    }
}

impl Mul for Dual64 {
    type Output = Self;
    fn mul(self, right: Self) -> Self::Output {
        Self {
            value: self.value * right.value,
            gradient: SparseGradient::linear_combination(
                &self.gradient,
                right.value,
                &right.gradient,
                self.value,
            ),
        }
    }
}

impl Div for Dual64 {
    type Output = Self;
    fn div(self, right: Self) -> Self::Output {
        let value = self.value / right.value;
        Self {
            value,
            gradient: SparseGradient::quotient(&self.gradient, &right.gradient, value, right.value),
        }
    }
}

impl Neg for Dual64 {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            value: -self.value,
            gradient: self.gradient.scaled(-1.0),
        }
    }
}

macro_rules! scalar_operation {
    ($trait:ident, $method:ident, $operator:tt) => {
        impl $trait<f64> for Dual64 {
            type Output = Self;
            fn $method(self, right: f64) -> Self::Output { self $operator Self::constant(right) }
        }
    };
}

scalar_operation!(Add, add, +);
scalar_operation!(Sub, sub, -);
scalar_operation!(Mul, mul, *);
scalar_operation!(Div, div, /);
