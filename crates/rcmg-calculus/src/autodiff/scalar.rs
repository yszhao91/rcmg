//! 原一/二阶Dual直接实现Traits共同合同；不再拥有第二份普通实数数学后端。
use super::{Dual64, SecondOrderDual64};
use rcmg_traits::DifferentiableScalar;

impl DifferentiableScalar for Dual64 {
    fn has_differentials(&self) -> bool {
        !self.gradient().entries().is_empty()
    }
    fn midpoint(self, other: Self) -> Self {
        Dual64::midpoint(self, other)
    }
    fn rem_euclid(self, modulus: Self) -> Self {
        Dual64::rem_euclid(self, modulus)
    }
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
    fn has_differentials(&self) -> bool {
        !self.gradient().entries().is_empty() || !self.hessian().entries().is_empty()
    }
    fn midpoint(self, other: Self) -> Self {
        SecondOrderDual64::midpoint(self, other)
    }
    fn rem_euclid(self, modulus: Self) -> Self {
        SecondOrderDual64::rem_euclid(self, modulus)
    }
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
