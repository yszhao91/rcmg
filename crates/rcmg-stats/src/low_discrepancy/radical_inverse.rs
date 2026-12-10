//! 基数先校验的数字反转；原生与WASM共享32位序号范围，不静默窄化。

/// 低差异序列的明确输入错误；没有除零、非终止或空成功回退。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SamplingError {
    /// 数字基数必须至少为2。
    InvalidBase,
    /// 原生外部序号超过0..2^32-1，不能隐式转成u32。
    IndexRange,
    /// Hammersley总数不在1..=2^32。
    InvalidCount,
    /// 索引不属于请求的有限Hammersley点集。
    IndexOutsideSet,
}
impl core::fmt::Display for SamplingError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::InvalidBase => "数字反转基数必须至少为2",
            Self::IndexRange => "采样序号超过32位范围",
            Self::InvalidCount => "Hammersley总数必须在1..=2^32",
            Self::IndexOutsideSet => "采样序号不属于Hammersley有限点集",
        })
    }
}
#[cfg(feature = "std")]
impl std::error::Error for SamplingError {}

/// 已验证基数的数字反转器，准备一次可跨多点/线程复用；输出f64无量纲[0,1)。
#[derive(Debug, Clone, Copy)]
pub struct RadicalInverse {
    base: u32,
    inverse_base: f64,
}
impl RadicalInverse {
    /// 拒绝0/1基数，然后缓存倒数；任意u32基数>=2合法，不承诺高维投影质量。
    pub fn new(base: u32) -> Result<Self, SamplingError> {
        if base < 2 {
            return Err(SamplingError::InvalidBase);
        }
        Ok(Self {
            base,
            inverse_base: 1. / f64::from(base),
        })
    }
    /// 原始已验证基数。
    pub fn base(&self) -> u32 {
        self.base
    }
    /// 随机访问一个序号，无分配。外部u64不能超过u32::MAX，含序号0。
    pub fn sample(&self, index: u64) -> Result<f64, SamplingError> {
        Ok(self.sample_u32(checked_index(index)?))
    }
    pub(super) const TWO: Self = Self {
        base: 2,
        inverse_base: 0.5,
    };
    pub(super) const THREE: Self = Self {
        base: 3,
        inverse_base: 1. / 3.,
    };
    pub(super) const FIVE: Self = Self {
        base: 5,
        inverse_base: 0.2,
    };
    pub(super) fn sample_u32(&self, index: u32) -> f64 {
        if self.base == 2 {
            // 标准位反转给出精确32位二进制小数，避免逐位浮点累加。
            return f64::from(index.reverse_bits()) * (1. / 4294967296.);
        }
        let mut remaining = u64::from(index);
        let base = u64::from(self.base);
        let mut reflected = 0_u64;
        let mut factor = 1.;
        while remaining != 0 {
            let digit = remaining % base;
            // u32输入的有效位数至多32；反转整数严格小于base*(u32::MAX+1)<=u64::MAX。
            reflected = reflected * base + digit;
            remaining /= base;
            factor *= self.inverse_base;
        }
        reflected as f64 * factor
    }
}
pub(super) fn checked_index(index: u64) -> Result<u32, SamplingError> {
    u32::try_from(index).map_err(|_| SamplingError::IndexRange)
}
