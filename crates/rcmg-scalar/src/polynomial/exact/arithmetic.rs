//! 复用 Expansion64 的有界算术；不允许溢出/下溢伪装成精确零。
use super::super::PolynomialError;
use crate::Expansion64;

pub(super) const MAX_DEGREE: usize = 16;
const MAX_COMPONENTS: usize = 128;
const MAX_WORK: usize = 2_000_000;

/// 有界展开式算术：单值最多128分量，一次上下文最多2,000,000分量运算。
/// 供精确多项式系数构造与同一Sturm核复用；失败不会返回截断值。
pub struct ExpansionArithmetic {
    remaining: usize,
}

impl Default for ExpansionArithmetic {
    fn default() -> Self {
        Self::new()
    }
}

impl ExpansionArithmetic {
    /// 创建一份独立的有限运算预算。
    pub fn new() -> Self {
        Self {
            remaining: MAX_WORK,
        }
    }
    fn charge(&mut self, work: usize) -> Result<(), PolynomialError> {
        self.remaining = self
            .remaining
            .checked_sub(work)
            .ok_or(PolynomialError::WorkLimit)?;
        Ok(())
    }
    /// 精确加法；检查输入、输出及预算。
    pub fn add(
        &mut self,
        a: &Expansion64,
        b: &Expansion64,
    ) -> Result<Expansion64, PolynomialError> {
        validate(a)?;
        validate(b)?;
        self.charge(a.components().len() + b.components().len())?;
        checked(a.add(b))
    }
    /// 精确减法；检查输入、输出及预算。
    pub fn sub(
        &mut self,
        a: &Expansion64,
        b: &Expansion64,
    ) -> Result<Expansion64, PolynomialError> {
        validate(a)?;
        validate(b)?;
        self.charge(a.components().len() + b.components().len())?;
        checked(a.sub(b))
    }
    /// 精确乘法；分量指数限[-450,450]，不将下溢当成零。
    pub fn mul(
        &mut self,
        a: &Expansion64,
        b: &Expansion64,
    ) -> Result<Expansion64, PolynomialError> {
        validate(a)?;
        validate(b)?;
        if a.sign() == 0 || b.sign() == 0 {
            return Ok(Expansion64::scalar(0.0));
        }
        // 分量指数[-450,450]连同两个53位尾数相乘仍有正常f64余量。
        for value in a.components().iter().chain(b.components()) {
            if *value != 0.0 && !(-450..=450).contains(&binary_exponent(*value)) {
                return Err(PolynomialError::ArithmeticRange);
            }
        }
        self.charge(a.components().len() * b.components().len())?;
        checked(a.mul(b))
    }
    /// 按2的整数幂可逆缩放；单步指数限[-512,512]。
    pub fn scale_power(
        &mut self,
        value: &Expansion64,
        exponent: i32,
    ) -> Result<Expansion64, PolynomialError> {
        validate(value)?;
        if !(-512..=512).contains(&exponent) {
            return Err(PolynomialError::InvalidOptions);
        }
        self.charge(value.components().len())?;
        let factor = f64::from_bits(((exponent + 1023) as u64) << 52);
        let mut result = Expansion64::scalar(0.0);
        for component in value.components() {
            let scaled = component * factor;
            if !scaled.is_finite() || scaled / factor != *component {
                return Err(PolynomialError::ArithmeticRange);
            }
            result = self.add(&result, &Expansion64::scalar(scaled))?;
        }
        checked(result)
    }
}

fn checked(value: Expansion64) -> Result<Expansion64, PolynomialError> {
    validate(&value)?;
    Ok(value)
}

pub(super) fn validate(value: &Expansion64) -> Result<(), PolynomialError> {
    if value.components().len() > MAX_COMPONENTS {
        return Err(PolynomialError::WorkLimit);
    }
    if value.components().iter().any(|c| !c.is_finite()) {
        return Err(PolynomialError::ArithmeticRange);
    }
    Ok(())
}

pub(super) fn binary_exponent(value: f64) -> i32 {
    let bits = value.abs().to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    if exponent == 0 {
        63 - (bits & ((1_u64 << 52) - 1)).leading_zeros() as i32 - 1074
    } else {
        exponent - 1023
    }
}
