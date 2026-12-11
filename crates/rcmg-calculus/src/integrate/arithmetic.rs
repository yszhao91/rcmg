//! 固定求积与采样求积共用有向域缩放；不复制结果范围/下溢规则。
use super::IntegrationError as Error;
use rcmg_traits::DifferentiableScalar;

pub(super) fn scale_mean<T: DifferentiableScalar, E>(
    mean: T,
    length: T,
    half: T,
) -> Result<T, Error<E>> {
    if !mean.value().is_finite() {
        return Err(Error::ArithmeticRange);
    }
    // 全长可表示时保一ulp/subnormal域；全长溢出才拆成两个半宽乘积。
    let value = if length.value().is_finite() {
        mean.clone() * length.clone()
    } else {
        let part = mean.clone() * half;
        part.clone() + part
    };
    if !value.value().is_finite()
        || (value.value() == 0.0 && mean.value() != 0.0 && length.value() != 0.0)
    {
        return Err(Error::ArithmeticRange);
    }
    Ok(value)
}
