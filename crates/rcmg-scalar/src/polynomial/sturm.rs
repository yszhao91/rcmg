//! 复用 Expansion64 的有界精确符号 Sturm 链。
use super::{
    PolynomialError,
    exact::{Budget, ExactPolynomial},
};
use crate::Expansion64;
use alloc::vec::Vec;

pub(super) struct Sequence {
    polynomials: Vec<ExactPolynomial>,
    budget: Budget,
    original: Vec<Expansion64>,
}

pub(super) fn sequence(polynomial: &[Expansion64]) -> Result<Sequence, PolynomialError> {
    let mut budget = Budget::new();
    let first = ExactPolynomial::new(polynomial, &mut budget)?;
    if first.is_zero() {
        return Err(PolynomialError::ZeroPolynomial);
    }
    let second = first.derivative(&mut budget)?;
    let mut polynomials = alloc::vec![first];
    if !second.is_zero() {
        polynomials.push(second);
    }
    while polynomials.len() >= 2 {
        let count = polynomials.len();
        let remainder =
            polynomials[count - 2].negative_remainder(&polynomials[count - 1], &mut budget)?;
        if remainder.is_zero() {
            break;
        }
        polynomials.push(remainder);
    }
    Ok(Sequence {
        polynomials,
        budget,
        original: polynomial.to_vec(),
    })
}
impl Sequence {
    pub fn residual(&mut self, parameter: f64) -> Result<f64, PolynomialError> {
        let value = super::exact::evaluate(&self.original, parameter, &mut self.budget)?
            .estimate()
            .abs();
        if value.is_finite() {
            Ok(value)
        } else {
            Err(PolynomialError::ArithmeticRange)
        }
    }
    pub fn is_root(&mut self, parameter: f64) -> Result<bool, PolynomialError> {
        Ok(self.polynomials[0].sign_at(parameter, &mut self.budget)? == 0)
    }
    /// 精确右侧符号差统计半开区间(lower,upper]，保留真重根与近根。
    pub fn root_count(&mut self, lower: f64, upper: f64) -> Result<usize, PolynomialError> {
        self.variations(lower)?
            .checked_sub(self.variations(upper)?)
            .ok_or(PolynomialError::DegenerateSequence)
    }
    fn variations(&mut self, parameter: f64) -> Result<usize, PolynomialError> {
        let mut previous = 0;
        let mut count = 0;
        for polynomial in &self.polynomials {
            let sign = polynomial.right_sign_at(parameter, &mut self.budget)?;
            if sign != 0 {
                if previous != 0 && previous != sign {
                    count += 1;
                }
                previous = sign;
            }
        }
        Ok(count)
    }
}
