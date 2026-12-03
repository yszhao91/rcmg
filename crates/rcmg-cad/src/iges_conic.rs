//! IGES Type 104 二次曲线参数模型。

use rcmg_core::{RcmgError, Result, XYZ};

/// IGES Type 104 二次曲线弧。
#[derive(Debug, Clone, PartialEq)]
pub struct IgesConicArc {
    /// Directory Entry 稳定序号。
    pub sequence: i32,
    /// 隐式方程 `Ax²+Bxy+Cy²+Dx+Ey+F=0` 的六个系数。
    pub coefficients: [f32; 6],
    /// 有向弧起点。
    pub start: XYZ<f32>,
    /// 有向弧终点。
    pub end: XYZ<f32>,
}

pub(crate) fn parse_conic(sequence: i32, values: &[&str]) -> Result<IgesConicArc> {
    if values.len() < 12 { return Err(parse_error("IGES Type 104 参数不足")) }
    let mut coefficients = [0.0_f32; 6];
    for (target, value) in coefficients.iter_mut().zip(values.iter().skip(1)) {
        *target = number(value)?;
    }
    let z = number(values[7])?;
    Ok(IgesConicArc {
        sequence, coefficients,
        start: XYZ::new(number(values[8])?, number(values[9])?, z),
        end: XYZ::new(number(values[10])?, number(values[11])?, z),
    })
}

fn number(value: &str) -> Result<f32> {
    value.trim().replace(['D', 'd'], "E").parse()
        .map_err(|_| parse_error("IGES Type 104 实数无效"))
}

fn parse_error(message: impl Into<alloc::string::String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}
