//! 有界展开式多项式；正比例伪余式保持 Sturm 符号，完全不做近似 GCD。
mod arithmetic;
use super::PolynomialError;
use crate::Expansion64;
use alloc::vec::Vec;
pub use arithmetic::ExpansionArithmetic;
pub(super) use arithmetic::ExpansionArithmetic as Budget;
use arithmetic::{MAX_DEGREE, binary_exponent};

#[derive(Clone)]
pub(super) struct ExactPolynomial {
    coefficients: Vec<Expansion64>,
}

impl ExactPolynomial {
    pub fn new(value: &[Expansion64], budget: &mut Budget) -> Result<Self, PolynomialError> {
        if value.is_empty() {
            return Err(PolynomialError::InvalidCoefficients);
        }
        if value.len() > MAX_DEGREE + 1 {
            return Err(PolynomialError::WorkLimit);
        }
        for coefficient in value {
            arithmetic::validate(coefficient)?;
        }
        let mut result = Self {
            coefficients: value.to_vec(),
        };
        result.normalize(budget)?;
        Ok(result)
    }
    pub fn is_zero(&self) -> bool {
        self.coefficients.is_empty()
    }
    pub fn degree(&self) -> usize {
        self.coefficients.len().saturating_sub(1)
    }
    pub fn derivative(&self, budget: &mut Budget) -> Result<Self, PolynomialError> {
        let mut coefficients = Vec::with_capacity(self.degree());
        for (index, value) in self.coefficients.iter().enumerate().skip(1) {
            coefficients.push(budget.mul(value, &Expansion64::scalar(index as f64))?);
        }
        let mut result = Self { coefficients };
        result.normalize(budget)?;
        Ok(result)
    }
    pub fn sign_at(&self, parameter: f64, budget: &mut Budget) -> Result<i8, PolynomialError> {
        let parameter = Expansion64::scalar(parameter);
        let mut value = Expansion64::scalar(0.0);
        for coefficient in self.coefficients.iter().rev() {
            let product = budget.mul(&value, &parameter)?;
            value = budget.add(&product, coefficient)?;
        }
        Ok(value.sign())
    }
    /// 共因子使整条Sturm链在端点归零时，第一个非零导数给出右侧极限符号。
    pub fn right_sign_at(
        &self,
        parameter: f64,
        budget: &mut Budget,
    ) -> Result<i8, PolynomialError> {
        let mut polynomial = self.clone();
        loop {
            let sign = polynomial.sign_at(parameter, budget)?;
            if sign != 0 || polynomial.degree() == 0 {
                return Ok(sign);
            }
            polynomial = polynomial.derivative(budget)?;
        }
    }
    pub fn negative_remainder(
        &self,
        divisor: &Self,
        budget: &mut Budget,
    ) -> Result<Self, PolynomialError> {
        if divisor.is_zero() {
            return Err(PolynomialError::ZeroPolynomial);
        }
        if divisor.degree() == 0 {
            return Ok(Self {
                coefficients: Vec::new(),
            });
        }
        let lead = divisor.coefficients.last().unwrap();
        let zero = Expansion64::scalar(0.0);
        let positive_lead = if lead.sign() < 0 {
            budget.sub(&zero, lead)?
        } else {
            lead.clone()
        };
        let mut remainder = self.clone();
        while !remainder.is_zero() && remainder.degree() >= divisor.degree() {
            let shift = remainder.degree() - divisor.degree();
            let mut factor = remainder.coefficients.last().unwrap().clone();
            if lead.sign() < 0 {
                factor = budget.sub(&zero, &factor)?;
            }
            for coefficient in &mut remainder.coefficients {
                *coefficient = budget.mul(coefficient, &positive_lead)?;
            }
            for (index, coefficient) in divisor.coefficients.iter().enumerate() {
                let product = budget.mul(&factor, coefficient)?;
                remainder.coefficients[index + shift] =
                    budget.sub(&remainder.coefficients[index + shift], &product)?;
            }
            if remainder.coefficients.last().is_some_and(|c| c.sign() != 0) {
                return Err(PolynomialError::ArithmeticRange);
            }
            remainder.normalize(budget)?;
        }
        for coefficient in &mut remainder.coefficients {
            *coefficient = budget.sub(&zero, coefficient)?;
        }
        Ok(remainder)
    }
    fn normalize(&mut self, budget: &mut Budget) -> Result<(), PolynomialError> {
        while self.coefficients.last().is_some_and(|c| c.sign() == 0) {
            self.coefficients.pop();
        }
        let largest = self
            .coefficients
            .iter()
            .flat_map(Expansion64::components)
            .map(|c| c.abs())
            .fold(0.0, f64::max);
        if largest == 0.0 {
            return Ok(());
        }
        let mut shift = -binary_exponent(largest);
        while shift != 0 {
            let step = shift.clamp(-512, 512);
            for coefficient in &mut self.coefficients {
                *coefficient = budget.scale_power(coefficient, step)?;
            }
            shift -= step;
        }
        Ok(())
    }
}

/// 对原始展开系数精确求值；近似值仅用于残差诊断，不参与根计数。
pub(super) fn evaluate(
    coefficients: &[Expansion64],
    parameter: f64,
    budget: &mut Budget,
) -> Result<Expansion64, PolynomialError> {
    let parameter = Expansion64::scalar(parameter);
    let mut value = Expansion64::scalar(0.0);
    for coefficient in coefficients.iter().rev() {
        let product = budget.mul(&value, &parameter)?;
        value = budget.add(&product, coefficient)?;
    }
    Ok(value)
}
