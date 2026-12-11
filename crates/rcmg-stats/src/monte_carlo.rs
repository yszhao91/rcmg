//! 原单位圆采样估计；积分正文归Calculus，本模块不复制积分或随机源。
use rcmg_core::{FloatScalar, XY};

/// 采样估计的输入/容量/取消错误；失败不携带可误用的部分估计。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimationError {
    /// 样本集不能为空。
    EmptySamples,
    /// 样本数量超过调用方预算。
    SampleBudget,
    /// 点非有限或不在[-1,1]²，保留原切片索引。
    InvalidSample {
        /// 原切片中的位置。
        index: usize,
    },
    /// 数量不能在工作标量中精确表示。
    CountRange,
    /// 调用者取消，未返回部分估计。
    Cancelled,
}
impl core::fmt::Display for EstimationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptySamples => f.write_str("采样估计需要非空样本"),
            Self::SampleBudget => f.write_str("采样估计超出样本预算"),
            Self::InvalidSample { index } => write!(f, "采样点{index}非有限或超出[-1,1]²"),
            Self::CountRange => f.write_str("样本数量不能由工作标量精确表示"),
            Self::Cancelled => f.write_str("采样估计已取消"),
        }
    }
}
#[cfg(feature = "std")]
impl std::error::Error for EstimationError {}

/// 使用外部样本的原Monte Carlo估计器，不拥有随机状态。
pub struct MonteCarlo;
impl MonteCarlo {
    /// 原生f32/f64的4×单位圆内样本比例；圆周上的样本计为内侧。
    ///
    /// 使用原XY、无量纲坐标，借用且不修改；O(n)时间/O(1)工作内存。
    /// 调用方应在`[-1,1]²`全方形或`[0,1]²`第一象限均匀取样；不检查分布/独立性。
    /// 低差异点只给确定性比例，不自动提供随机估计的置信区间或误差证书。
    pub fn estimate_pi<T: FloatScalar + Into<f64>>(
        samples: &[XY<T>],
        max_samples: usize,
    ) -> Result<T, EstimationError> {
        Self::estimate_pi_with(samples, max_samples, || false)
    }

    /// 可取消的原估计；每点处理前检查取消，失败不返回部分比例。
    pub fn estimate_pi_with<T, C>(
        samples: &[XY<T>],
        max_samples: usize,
        mut cancelled: C,
    ) -> Result<T, EstimationError>
    where
        T: FloatScalar + Into<f64>,
        C: FnMut() -> bool,
    {
        if samples.is_empty() {
            return Err(EstimationError::EmptySamples);
        }
        if samples.len() > max_samples {
            return Err(EstimationError::SampleBudget);
        }
        if samples.len() as u128 > (1_u128 << T::MANTISSA_DIGITS.min(usize::BITS)) {
            return Err(EstimationError::CountRange);
        }
        let mut inside = 0_usize;
        for (index, point) in samples.iter().enumerate() {
            if cancelled() {
                return Err(EstimationError::Cancelled);
            }
            if !point.x.into().is_finite()
                || !point.y.into().is_finite()
                || point.x.abs() > T::ONE
                || point.y.abs() > T::ONE
            {
                return Err(EstimationError::InvalidSample { index });
            }
            if point.x * point.x + point.y * point.y <= T::ONE {
                inside += 1;
            }
        }
        Ok(T::from_f64(4.) * (T::from_f64(inside as f64) / T::from_f64(samples.len() as f64)))
    }
}
