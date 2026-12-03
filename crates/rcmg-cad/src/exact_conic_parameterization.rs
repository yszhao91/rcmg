//! 平面隐式中心二次曲线到三维参数椭圆的规范化。

use core::fmt;

use crate::{ExactEllipse3, ExactPlaneConic};

/// 隐式中心二次曲线参数化错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactConicParameterError {
    /// 二次型不可逆或退化。
    DegenerateQuadratic,
    /// 二次曲线没有有限实椭圆参数化。
    NotRealEllipse,
}

impl fmt::Display for ExactConicParameterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DegenerateQuadratic => formatter.write_str("隐式二次曲线的二次型退化"),
            Self::NotRealEllipse => formatter.write_str("隐式二次曲线不是有限实椭圆"),
        }
    }
}

/// 将圆或椭圆型隐式平面二次曲线转换为三维参数椭圆。
pub fn parameterize_elliptic_conic(
    conic: ExactPlaneConic,
    tolerance: f32,
) -> Result<ExactEllipse3, ExactConicParameterError> {
    let [a, b, c, d, e, _] = conic.coefficients;
    let determinant = a * c - 0.25 * b * b;
    if !determinant.is_finite() || determinant.abs() <= tolerance {
        return Err(ExactConicParameterError::DegenerateQuadratic);
    }
    let center_x = -(c * d - 0.5 * b * e) / (2.0 * determinant);
    let center_y = -(-0.5 * b * d + a * e) / (2.0 * determinant);
    let centered_value = evaluate(conic.coefficients, center_x, center_y);
    let angle = 0.5 * b.atan2(a - c);
    let cosine = angle.cos();
    let sine = angle.sin();
    let lambda_u = a * cosine * cosine + b * cosine * sine + c * sine * sine;
    let lambda_v = a * sine * sine - b * cosine * sine + c * cosine * cosine;
    let radius_u_squared = -centered_value / lambda_u;
    let radius_v_squared = -centered_value / lambda_v;
    if !radius_u_squared.is_finite()
        || !radius_v_squared.is_finite()
        || radius_u_squared <= tolerance * tolerance
        || radius_v_squared <= tolerance * tolerance
    {
        return Err(ExactConicParameterError::NotRealEllipse);
    }
    let center = conic.origin + conic.axis_u * center_x + conic.axis_v * center_y;
    let direction_u = conic.axis_u * cosine + conic.axis_v * sine;
    let direction_v = conic.axis_u * -sine + conic.axis_v * cosine;
    Ok(ExactEllipse3 {
        center,
        axis_u: direction_u * radius_u_squared.sqrt(),
        axis_v: direction_v * radius_v_squared.sqrt(),
    })
}

fn evaluate(coefficients: [f32; 6], x: f32, y: f32) -> f32 {
    let [a, b, c, d, e, f] = coefficients;
    a * x * x + b * x * y + c * y * y + d * x + e * y + f
}
