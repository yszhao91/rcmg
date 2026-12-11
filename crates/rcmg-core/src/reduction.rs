//! 通用实数归约；几何、动态向量、AD与谱分解共享原缩放/补偿正文。
use crate::FloatScalar;
use rcmg_traits::DifferentiableScalar;

/// 先归一化再平方，避免可表示范数的中间平方溢出或下溢。
/// 空输入返回零；遇到首个非有限输入返回其绝对值；结果超出标量域时可为无穷。
/// 迭代器读取两遍，归约不创建额外容器；AD标量的Clone/算术可能分配梯度。
/// 单位与输入相同，调用方负责拒绝非法结果；零范数不是可微性证书。
pub fn norm<T: DifferentiableScalar>(values: impl Iterator<Item = T> + Clone) -> T {
    let mut scale = T::constant(0.0);
    for value in values.clone() {
        let absolute = value.abs_value();
        if !absolute.value().is_finite() {
            return absolute;
        }
        if absolute.value() > scale.value() {
            scale = absolute;
        }
    }
    if scale.value() == 0.0 {
        return scale;
    }
    scale.clone()
        * sum(values.map(|v| {
            let n = v / scale.clone();
            n.clone() * n
        }))
        .sqrt()
}

/// 补偿求和，保留原谱分解的累加次序与舍入合同。
pub fn sum<T: DifferentiableScalar>(values: impl Iterator<Item = T>) -> T {
    let mut accumulator = CompensatedSum::new();
    for value in values {
        accumulator.add(value);
    }
    accumulator.total()
}

/// 原补偿求和的流式状态；多路几何矩积分与迭代器归约共享同一正文。
/// 不保证正确舍入；非有限值和中间溢出由数值调用方检查。
/// 标量可拥有梯度；泛型Clone/算术成本不等同普通浮点。
#[derive(Clone, Copy, Debug)]
pub struct CompensatedSum<T> {
    total: T,
    correction: T,
}
impl<T: DifferentiableScalar> CompensatedSum<T> {
    /// 创建零状态；累加项须使用同一量纲。
    pub fn new() -> Self {
        Self {
            total: T::constant(0.0),
            correction: T::constant(0.0),
        }
    }
    /// 累加一项，保持原 `sum` 的次序和舍入合同。
    pub fn add(&mut self, value: T) {
        let next = value - self.correction.clone();
        let updated = self.total.clone() + next.clone();
        self.correction = (updated.clone() - self.total.clone()) - next;
        self.total = updated;
    }
    /// 当前浮点和，不是误差区间。
    pub fn total(&self) -> T {
        self.total.clone()
    }
}
impl<T: DifferentiableScalar> Default for CompensatedSum<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// 在线均值的明确失败；不是统计方差或精度证书。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeanError {
    /// 没有输入值。
    Empty,
    /// 输入含非有限值。
    NonFinite,
    /// 计数溢出或不能由工作标量精确表示。
    CountRange,
    /// 中间值不能由工作标量表示。
    ArithmeticRange,
}
impl core::fmt::Display for MeanError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Empty => "均值输入为空",
            Self::NonFinite => "均值输入非有限",
            Self::CountRange => "均值计数超出工作标量范围",
            Self::ArithmeticRange => "均值运算超出工作标量范围",
        })
    }
}
impl core::error::Error for MeanError {}

/// 无分配、单遍的原生浮点均值；避免先求总和及逐项除n的中间溢出。
///
/// 使用增量差更新；异号大数的差溢出时改用凸组合。不重放迭代器/回调。
/// 返回值单位与输入相同；空/非有限/计数范围明确报错。
/// 调用方限定迭代器工作量；本函数不检查样本独立性，不提供误差/正确舍入证书。
/// 舍入与抵消仍可能丢失小量；不是超累加器或精确有理平均。
pub fn mean<T: FloatScalar + Into<f64>>(values: impl Iterator<Item = T>) -> Result<T, MeanError> {
    let mut count = 0_usize;
    let mut result = T::ZERO;
    for value in values {
        if !value.into().is_finite() {
            return Err(MeanError::NonFinite);
        }
        count = count.checked_add(1).ok_or(MeanError::CountRange)?;
        if count as u128 > (1_u128 << T::MANTISSA_DIGITS.min(usize::BITS)) {
            return Err(MeanError::CountRange);
        }
        if count == 1 {
            result = value;
            continue;
        }
        let n = T::from_f64(count as f64);
        let difference = value - result;
        result = if difference.into().is_finite() {
            result + difference / n
        } else {
            let t = T::ONE / n;
            result * (T::ONE - t) + value * t
        };
        if !result.into().is_finite() {
            return Err(MeanError::ArithmeticRange);
        }
    }
    if count == 0 {
        Err(MeanError::Empty)
    } else {
        Ok(result)
    }
}

/// Core坐标/四元数共用的检查归一化；固定维度栈数组，热路径无分配。
/// 将原Quat的缩放正文归集于此，XYZ和Quat不各留一套尺度/有限值准入。
pub(crate) fn unit_array<T: FloatScalar, const N: usize>(values: [T; N]) -> Option<[T; N]> {
    let mut scale = T::ZERO;
    for x in values {
        if x.abs().partial_cmp(&(T::ONE / T::ZERO)) != Some(core::cmp::Ordering::Less) {
            return None;
        }
        scale = scale.max(x.abs());
    }
    if scale == T::ZERO {
        return None;
    }
    let values = values.map(|v| v / scale);
    let length = norm(values.into_iter());
    Some(values.map(|v| v / length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_keeps_representable_large_and_small_lengths() {
        for s in [1e-30_f32, 1e30] {
            assert!((norm([3.0 * s, 4.0 * s].into_iter()) / (5.0 * s) - 1.0).abs() < 2e-7);
        }
        for s in [1e-200_f64, 1e200] {
            assert!((norm([3.0 * s, 4.0 * s].into_iter()) / (5.0 * s) - 1.0).abs() < 1e-15);
        }
    }

    #[test]
    fn norm_preserves_empty_zero_and_nonfinite_contract() {
        assert_eq!(norm(core::iter::empty::<f64>()), 0.0);
        assert_eq!(norm([0.0_f32, -0.0].into_iter()), 0.0);
        assert!(norm([1.0_f64, f64::NAN].into_iter()).is_nan());
        assert!(norm([1.0_f64, f64::INFINITY].into_iter()).is_infinite());
    }

    #[test]
    fn compensated_sum_retains_small_addends() {
        let values = core::iter::once(1e16_f64)
            .chain(core::iter::repeat_n(1.0, 100))
            .chain(core::iter::once(-1e16));
        assert_eq!(sum(values), 100.0);
    }
}
