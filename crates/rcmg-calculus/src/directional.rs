//! 向量函数沿时间状态路径的一阶和二阶方向导数。

use alloc::vec::Vec;
use core::fmt;

/// 中心差分方向导数结果。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectionalDerivativeReport {
    /// 路径原点的函数值。
    pub value: Vec<f64>,
    /// 沿路径参数的一阶导数。
    pub first: Vec<f64>,
    /// 沿路径参数的二阶导数。
    pub second: Vec<f64>,
    /// 函数求值次数，固定为三次。
    pub evaluations: usize,
}

/// 方向导数求值错误。
#[derive(Debug, Clone, PartialEq)]
pub enum DirectionalDerivativeError<E> {
    /// 领域函数求值失败。
    Evaluation(E),
    /// 时间、状态、方向或步长非法。
    InvalidInput,
    /// 三次求值返回了不同维数。
    DimensionChanged,
    /// 求值结果包含非有限数。
    NonFiniteValue,
}

impl<E: fmt::Display> fmt::Display for DirectionalDerivativeError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluation(error) => write!(formatter, "方向导数求值失败：{error}"),
            Self::InvalidInput => formatter.write_str("方向导数输入非法"),
            Self::DimensionChanged => formatter.write_str("方向导数函数输出维数发生变化"),
            Self::NonFiniteValue => formatter.write_str("方向导数求值包含非有限数"),
        }
    }
}

/// 计算 `f(t+s, x+s*d)` 在 `s=0` 处的一阶和二阶中心差分。
pub fn try_directional_derivatives<F, E>(
    time: f64,
    state: &[f64],
    direction: &[f64],
    step: f64,
    mut function: F,
) -> Result<DirectionalDerivativeReport, DirectionalDerivativeError<E>>
where
    F: FnMut(f64, &[f64]) -> Result<Vec<f64>, E>,
{
    if !time.is_finite()
        || !step.is_finite()
        || step <= 0.0
        || state.len() != direction.len()
        || state
            .iter()
            .chain(direction)
            .any(|value| !value.is_finite())
    {
        return Err(DirectionalDerivativeError::InvalidInput);
    }
    let plus_state = state
        .iter()
        .zip(direction)
        .map(|(value, tangent)| value + step * tangent)
        .collect::<Vec<_>>();
    let minus_state = state
        .iter()
        .zip(direction)
        .map(|(value, tangent)| value - step * tangent)
        .collect::<Vec<_>>();
    let value = function(time, state).map_err(DirectionalDerivativeError::Evaluation)?;
    let plus =
        function(time + step, &plus_state).map_err(DirectionalDerivativeError::Evaluation)?;
    let minus =
        function(time - step, &minus_state).map_err(DirectionalDerivativeError::Evaluation)?;
    if plus.len() != value.len() || minus.len() != value.len() {
        return Err(DirectionalDerivativeError::DimensionChanged);
    }
    if value
        .iter()
        .chain(&plus)
        .chain(&minus)
        .any(|number| !number.is_finite())
    {
        return Err(DirectionalDerivativeError::NonFiniteValue);
    }
    let first = plus
        .iter()
        .zip(&minus)
        .map(|(plus, minus)| (plus - minus) / (2.0 * step))
        .collect();
    let second = plus
        .iter()
        .zip(&value)
        .zip(&minus)
        .map(|((plus, value), minus)| (plus - 2.0 * value + minus) / (step * step))
        .collect();
    Ok(DirectionalDerivativeReport {
        value,
        first,
        second,
        evaluations: 3,
    })
}
