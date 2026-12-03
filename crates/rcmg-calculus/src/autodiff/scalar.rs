//! 可由普通浮点和 Dual 共同实现的可微标量契约。

use core::ops::{Add, Div, Mul, Neg, Sub};

use super::{Dual64, SecondOrderDual64};

/// 领域残差表达式所需的一阶可微标量能力。
pub trait DifferentiableScalar:
    Clone
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// 从常量构造标量。
    fn constant(value: f64) -> Self;
    /// 返回用于分段选择和诊断的当前数值。
    fn value(&self) -> f64;
    /// 正弦函数。
    fn sin(self) -> Self;
    /// 余弦函数。
    fn cos(self) -> Self;
    /// 二参数反正切。
    fn atan2(self, other: Self) -> Self;
    /// 平方根。
    fn sqrt(self) -> Self;
    /// 双曲正弦。
    fn sinh(self) -> Self;
    /// 双曲余弦。
    fn cosh(self) -> Self;
    /// 分段绝对值，零点采用右导数。
    fn abs(self) -> Self {
        if self.value() >= 0.0 { self } else { -self }
    }
}

impl DifferentiableScalar for f64 {
    fn constant(value: f64) -> Self {
        value
    }
    fn value(&self) -> f64 {
        *self
    }
    fn sin(self) -> Self {
        libm::sin(self)
    }
    fn cos(self) -> Self {
        libm::cos(self)
    }
    fn atan2(self, other: Self) -> Self {
        libm::atan2(self, other)
    }
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    fn sinh(self) -> Self {
        libm::sinh(self)
    }
    fn cosh(self) -> Self {
        libm::cosh(self)
    }
}

impl DifferentiableScalar for Dual64 {
    fn constant(value: f64) -> Self {
        Dual64::constant(value)
    }
    fn value(&self) -> f64 {
        Dual64::value(self)
    }
    fn sin(self) -> Self {
        Dual64::sin(self)
    }
    fn cos(self) -> Self {
        Dual64::cos(self)
    }
    fn atan2(self, other: Self) -> Self {
        Dual64::atan2(self, other)
    }
    fn sqrt(self) -> Self {
        Dual64::sqrt(self)
    }
    fn sinh(self) -> Self {
        Dual64::sinh(self)
    }
    fn cosh(self) -> Self {
        Dual64::cosh(self)
    }
}

impl DifferentiableScalar for SecondOrderDual64 {
    fn constant(value: f64) -> Self {
        SecondOrderDual64::constant(value)
    }
    fn value(&self) -> f64 {
        SecondOrderDual64::value(self)
    }
    fn sin(self) -> Self {
        SecondOrderDual64::sin(self)
    }
    fn cos(self) -> Self {
        SecondOrderDual64::cos(self)
    }
    fn atan2(self, other: Self) -> Self {
        SecondOrderDual64::atan2(self, other)
    }
    fn sqrt(self) -> Self {
        SecondOrderDual64::sqrt(self)
    }
    fn sinh(self) -> Self {
        SecondOrderDual64::sinh(self)
    }
    fn cosh(self) -> Self {
        SecondOrderDual64::cosh(self)
    }
}
