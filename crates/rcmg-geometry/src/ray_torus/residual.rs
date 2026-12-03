//! 原始输入精度下的管壁距离验收；平方不等式避免开方/单位轴舍入误放行。
use super::{coefficients::dot, conditioning::ConditionedLine};
use rcmg_scalar::{Expansion64 as E, ExpansionArithmetic as Arithmetic, PolynomialError};

impl ConditionedLine {
    pub fn surface_within_tolerance(
        &self,
        parameter: f32,
        tolerance: f64,
        arithmetic: &mut Arithmetic,
    ) -> Result<bool, PolynomialError> {
        let point = self.point_at(f64::from(parameter), arithmetic)?;
        let axis = self.scaled_axis();
        let point2 = dot(&point, &point, arithmetic)?;
        let axis2 = dot(&axis, &axis, arithmetic)?;
        let height = dot(&point, &axis, arithmetic)?;
        let height2 = arithmetic.mul(&height, &height)?;
        let radial = arithmetic.mul(&point2, &axis2)?;
        let radial = arithmetic.sub(&radial, &height2)?;
        if radial.sign() < 0 {
            return Err(PolynomialError::ArithmeticRange);
        }
        let major2 = arithmetic.mul(&E::scalar(self.major), &E::scalar(self.major))?;
        let radial = arithmetic.mul(&radial, &major2)?;
        let radial = arithmetic.mul(&radial, &E::scalar(4.0))?;
        let base = arithmetic.add(&point2, &major2)?;
        // tolerance/scale是2的幂缩放；若下溢损失精度，不能伪装精确比较。
        let normalized_tolerance = tolerance / self.scale;
        if !normalized_tolerance.is_finite() || normalized_tolerance * self.scale != tolerance {
            return Err(PolynomialError::ArithmeticRange);
        }
        let tolerance = E::scalar(normalized_tolerance);
        let lower = arithmetic.sub(&E::scalar(self.minor), &tolerance)?;
        let lower = if lower.sign() <= 0 {
            E::scalar(0.0)
        } else {
            arithmetic.mul(&lower, &lower)?
        };
        let upper = arithmetic.add(&E::scalar(self.minor), &tolerance)?;
        let upper = arithmetic.mul(&upper, &upper)?;
        // 令A=|P|²+R²，B=2Rρ>=0。外/内分支的管截面距离平方是A∓B。
        // |sqrt(A∓B)-r|<=ε 等价于 max(r-ε,0)²<=A∓B<=(r+ε)²。
        // B²=radial/axis2；先按符号判断，再平方清分母，避免额外根。
        let outer_lower = arithmetic.sub(&base, &lower)?;
        let outer_upper = arithmetic.sub(&base, &upper)?;
        if above_sqrt(&outer_lower, &radial, &axis2, arithmetic)?
            && below_sqrt(&outer_upper, &radial, &axis2, arithmetic)?
        {
            return Ok(true);
        }
        // r>=R的参数支撑面保留负径向分支；不为其实体合法性背书。
        let inner_lower = arithmetic.sub(&lower, &base)?;
        let inner_upper = arithmetic.sub(&upper, &base)?;
        Ok(below_sqrt(&inner_lower, &radial, &axis2, arithmetic)?
            && above_sqrt(&inner_upper, &radial, &axis2, arithmetic)?)
    }
}

fn above_sqrt(
    value: &E,
    square: &E,
    denominator: &E,
    arithmetic: &mut Arithmetic,
) -> Result<bool, PolynomialError> {
    if value.sign() < 0 {
        return Ok(false);
    }
    Ok(compare_squared(value, square, denominator, arithmetic)? >= 0)
}

fn below_sqrt(
    value: &E,
    square: &E,
    denominator: &E,
    arithmetic: &mut Arithmetic,
) -> Result<bool, PolynomialError> {
    if value.sign() <= 0 {
        return Ok(true);
    }
    Ok(compare_squared(value, square, denominator, arithmetic)? <= 0)
}

fn compare_squared(
    value: &E,
    square: &E,
    denominator: &E,
    arithmetic: &mut Arithmetic,
) -> Result<i8, PolynomialError> {
    let value2 = arithmetic.mul(value, value)?;
    let value2 = arithmetic.mul(&value2, denominator)?;
    Ok(arithmetic.sub(&value2, square)?.sign())
}
