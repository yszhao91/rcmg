//! 固定求积与采样求积共用有向域缩放；不复制结果范围/下溢规则。
use super::IntegrationError as Error;
use rcmg_core::FloatScalar;

pub(super) fn scale_mean<T: FloatScalar + Into<f64>, E>(
    mean: T,
    length: T,
    half: T,
) -> Result<T, Error<E>> {
    if !mean.into().is_finite() {
        return Err(Error::ArithmeticRange);
    }
    // 全长可表示时保一ulp/subnormal域；全长溢出才拆成两个半宽乘积。
    let value = if length.into().is_finite() {
        mean * length
    } else {
        let part = mean * half;
        part + part
    };
    if !value.into().is_finite() || (value == T::ZERO && mean != T::ZERO) {
        return Err(Error::ArithmeticRange);
    }
    Ok(value)
}
