//! 可复用的一维复数 Fourier 变换；FFT 实现唯一委托 RustFFT，不复制数值内核。
//!
//! 仅 `fft` 特性启用。正变换指数为负，逆变换为正，两者均不归一化；往返需除 N。
//! 计划与 scratch 在构造时持有，变换不分配；数据借用调用方。非有限输入遵循 IEEE
//! 传播，领域适配负责输入有效性。长度和 scratch 限额不等于第三方计划的总内存限额。
use std::sync::Arc;

pub use rcmg_scalar::Complex;
use rustfft::{Fft, FftPlanner};
mod scalar;
pub use scalar::FourierScalar;

/// RCMG规范的变换方向，不暴露后端枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FftDirection {
    /// 负指数的正向变换，不归一化。
    Forward,
    /// 正指数的逆向变换，不归一化。
    Inverse,
}

/// 变换长度与常驻 scratch 的元素上限；不是字节数。
#[derive(Debug, Clone, Copy)]
pub struct FourierBudget {
    /// 允许的最大变换长度。
    pub max_len: usize,
    /// 允许的最大临时复数元素数量。
    pub max_scratch_len: usize,
}

impl Default for FourierBudget {
    fn default() -> Self {
        Self {
            max_len: 65_536,
            max_scratch_len: 262_144,
        }
    }
}

/// Fourier 输入或工作区准入失败，失败调用不修改输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FourierError {
    /// 长度不能为零。
    EmptyTransform,
    /// 长度或计划要求的 scratch 超预算。
    BudgetExceeded,
    /// 输入长度必须恰好等于计划长度。
    LengthMismatch,
    /// 该复数切片长度不能表示为Rust有效分配布局。
    LengthNotRepresentable,
    /// scratch 无法分配。
    AllocationFailed,
}

impl std::fmt::Display for FourierError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Fourier变换失败: {self:?}")
    }
}
impl std::error::Error for FourierError {}

/// 可重复使用的 f32/f64 Fourier 计划；每个可变实例独占 scratch。
pub struct FourierPlan<T: FourierScalar> {
    plan: Arc<dyn Fft<T>>,
    scratch: Vec<Complex<T>>,
}

impl<T: FourierScalar> FourierPlan<T> {
    /// 在控制路径创建计划；第三方 planner 的内部内存不提供可恢复分配失败合同。
    pub fn new(
        len: usize,
        direction: FftDirection,
        budget: FourierBudget,
    ) -> Result<Self, FourierError> {
        if len == 0 {
            return Err(FourierError::EmptyTransform);
        }
        if len > budget.max_len {
            return Err(FourierError::BudgetExceeded);
        }
        std::alloc::Layout::array::<Complex<T>>(len)
            .map_err(|_| FourierError::LengthNotRepresentable)?;
        let direction = match direction {
            FftDirection::Forward => rustfft::FftDirection::Forward,
            FftDirection::Inverse => rustfft::FftDirection::Inverse,
        };
        let plan = FftPlanner::<T>::new().plan_fft(len, direction);
        let scratch_len = plan.get_inplace_scratch_len();
        if scratch_len > budget.max_scratch_len {
            return Err(FourierError::BudgetExceeded);
        }
        let mut scratch = Vec::new();
        scratch
            .try_reserve_exact(scratch_len)
            .map_err(|_| FourierError::AllocationFailed)?;
        scratch.resize(scratch_len, Complex::new(T::ZERO, T::ZERO));
        Ok(Self { plan, scratch })
    }

    /// 原地执行一个完整窗口；计划及工作区复用，不创建临时 Vec。
    pub fn process(&mut self, values: &mut [Complex<T>]) -> Result<(), FourierError> {
        if values.len() != self.plan.len() {
            return Err(FourierError::LengthMismatch);
        }
        self.plan.process_with_scratch(values, &mut self.scratch);
        Ok(())
    }
}
