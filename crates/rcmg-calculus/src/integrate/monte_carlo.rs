//! 唯一采样积分正文；外部样本显式传入，不内藏或复制随机数发生器。
use super::IntegrationError as Error;
use core::convert::Infallible;
use rcmg_core::{
    FloatScalar,
    reduction::{MeanError, mean},
};

/// 在 `[a,b]` 估计积分；样本无量纲 `[0,1]`，结果单位为函数值单位×参数单位。
///
/// 原生f32/f64、借用样本，O(n)时间/O(1)工作内存，不修改作者数据。
/// 全部样本/边界先校验；空样本、超预算、非有限输入在函数回调前拒绝。
/// 零域不调用函数，逆向保符号；函数错误（含调用方取消）原样传播，不给部分值。
/// 实际求值数为样本数（零域为0）；预算同时限制预检样本数。
/// 独立均匀采样假设归调用方；任意点列/低差异序列不自动获得无偏或误差证书。
/// 使用Core单遍在线均值；舍入/抵消可丢失小量，无误差或正确舍入证书。
/// 检出的非有限中间量，或非零均值在域缩放时下溢为零会报错；均值自身舍入仍可丢失小量。
pub fn monte_carlo_with<T, F, E>(
    mut f: F,
    a: T,
    b: T,
    samples: &[T],
    max_evaluations: usize,
) -> Result<T, Error<E>>
where
    T: FloatScalar + Into<f64>,
    F: FnMut(T) -> Result<T, E>,
{
    if !a.into().is_finite() || !b.into().is_finite() || samples.is_empty() {
        return Err(Error::InvalidInput);
    }
    if samples.len() > max_evaluations {
        return Err(Error::EvaluationBudget);
    }
    if samples.len() as u128 > (1_u128 << T::MANTISSA_DIGITS.min(usize::BITS)) {
        return Err(Error::RoundoffLimit);
    }
    if samples
        .iter()
        .any(|&u| !u.into().is_finite() || u < T::ZERO || u > T::ONE)
    {
        return Err(Error::InvalidInput);
    }
    if a == b {
        return Ok(T::ZERO);
    }
    let mid = T::from_f64(a.into().midpoint(b.into()));
    let length = b - a;
    let half = if length.into().is_finite() {
        length * T::from_f64(0.5)
    } else {
        b * T::from_f64(0.5) - a * T::from_f64(0.5)
    };
    let mut failure = None;
    let average = mean(samples.iter().map_while(|&u| {
        let point = if u == T::ZERO {
            a
        } else if u == T::ONE {
            b
        } else {
            mid + half * (T::from_f64(2.) * u - T::ONE)
        };
        if !point.into().is_finite() {
            failure = Some(Error::ArithmeticRange);
            return None;
        }
        let value = match f(point) {
            Ok(value) => value,
            Err(error) => {
                failure = Some(Error::Function(error));
                return None;
            }
        };
        if !value.into().is_finite() {
            failure = Some(Error::NonFiniteValue);
            return None;
        }
        Some(value)
    }));
    if let Some(error) = failure {
        return Err(error);
    }
    let average = average.map_err(|error| match error {
        MeanError::Empty => Error::InvalidInput,
        MeanError::NonFinite => Error::NonFiniteValue,
        MeanError::CountRange => Error::RoundoffLimit,
        MeanError::ArithmeticRange => Error::ArithmeticRange,
    })?;
    super::arithmetic::scale_mean(average, length, half)
}

/// 有限便捷入口，最多100万样本；不再接受隐式固定种子/样本数量。
/// ```
/// let samples=[0.1_f64,0.3,0.5,0.7,0.9];
/// let value=rcmg_calculus::monte_carlo(|x|x*x,0.,1.,&samples).unwrap();
/// assert!((value-0.33).abs()<1e-14);
/// ```
pub fn monte_carlo<T, F>(mut f: F, a: T, b: T, samples: &[T]) -> Result<T, Error<Infallible>>
where
    T: FloatScalar + Into<f64>,
    F: FnMut(T) -> T,
{
    monte_carlo_with(|x| Ok(f(x)), a, b, samples, 1_000_000)
}
