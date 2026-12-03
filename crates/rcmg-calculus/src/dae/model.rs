use alloc::vec::Vec;
use core::fmt;

/// BDF 时间离散阶数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdfOrder {
    /// 一阶后向欧拉，数值阻尼较强但稳健。
    One,
    /// 首步采用一阶，后续等步长区间采用二阶 BDF。
    Two,
}

/// 隐式 BDF 求解配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DaeOptions {
    /// 固定目标步长；末步允许缩短。
    pub step_size: f64,
    /// 最大时间步数。
    pub maximum_steps: usize,
    /// 每个时间步的最大牛顿迭代次数。
    pub maximum_newton_iterations: usize,
    /// 绝对残差容差。
    pub absolute_tolerance: f64,
    /// 相对残差容差。
    pub relative_tolerance: f64,
    /// 状态校正收敛容差。
    pub step_tolerance: f64,
    /// Armijo 下降系数。
    pub armijo_coefficient: f64,
    /// 最大回溯次数。
    pub maximum_line_search_iterations: usize,
    /// 是否要求初始状态满足 DAE 残差。
    pub require_consistent_initial_state: bool,
    /// 时间离散阶数。
    pub order: BdfOrder,
}

impl Default for DaeOptions {
    fn default() -> Self {
        Self {
            step_size: 1.0e-3,
            maximum_steps: 100_000,
            maximum_newton_iterations: 20,
            absolute_tolerance: 1.0e-9,
            relative_tolerance: 1.0e-7,
            step_tolerance: 1.0e-10,
            armijo_coefficient: 1.0e-4,
            maximum_line_search_iterations: 10,
            require_consistent_initial_state: true,
            order: BdfOrder::Two,
        }
    }
}

/// 一个已接受的 DAE 时间样本。
#[derive(Debug, Clone, PartialEq)]
pub struct DaeSample {
    /// 样本时间。
    pub time: f64,
    /// 广义状态。
    pub state: Vec<f64>,
    /// 与离散方程一致的状态导数。
    pub derivative: Vec<f64>,
    /// 当前时间步消耗的牛顿迭代次数。
    pub newton_iterations: usize,
    /// 接受时的缩放残差范数。
    pub residual_norm: f64,
}

/// DAE 求解结果和诊断信息。
#[derive(Debug, Clone, PartialEq)]
pub struct DaeSolution {
    /// 包含初值在内的全部已接受样本。
    pub samples: Vec<DaeSample>,
    /// 总牛顿迭代次数。
    pub total_newton_iterations: usize,
    /// 发生过回溯的时间步数量。
    pub damped_steps: usize,
}

/// 隐式 DAE 求解错误。
#[derive(Debug, Clone, PartialEq)]
pub enum DaeSolveError<SystemError, LinearError> {
    /// 输入维数、时间或配置无效。
    InvalidInput,
    /// 系统返回了错误维数。
    DimensionChanged,
    /// 系统产生非有限值。
    NonFiniteValue,
    /// 初始状态不满足一致性要求。
    InconsistentInitialState {
        /// 初始状态对应的系统残差向量二范数，单位随系统方程的残差定义。
        residual_norm: f64,
    },
    /// 达到最大时间步数。
    MaximumSteps,
    /// 牛顿迭代未在预算内收敛。
    NewtonDidNotConverge {
        /// 牛顿迭代未收敛时的模型时间，单位随系统时间变量的定义。
        time: f64,
        /// 迭代终止时的系统残差向量二范数，单位随系统方程的残差定义。
        residual_norm: f64,
    },
    /// 牛顿方向无法通过回溯获得下降。
    LineSearchFailed {
        /// 线搜索失败时的模型时间，单位随系统时间变量的定义。
        time: f64,
        /// 线搜索终止时的系统残差向量二范数，单位随系统方程的残差定义。
        residual_norm: f64,
    },
    /// 领域系统计算失败。
    System(SystemError),
    /// 线性后端失败。
    Linear(LinearError),
}

impl<S: fmt::Display, L: fmt::Display> fmt::Display for DaeSolveError<S, L> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => write!(formatter, "DAE 输入或配置无效"),
            Self::DimensionChanged => write!(formatter, "DAE 系统返回了不一致的维数"),
            Self::NonFiniteValue => write!(formatter, "DAE 系统产生了非有限值"),
            Self::InconsistentInitialState { residual_norm } => {
                write!(formatter, "DAE 初值不一致，残差为 {residual_norm:e}")
            }
            Self::MaximumSteps => write!(formatter, "DAE 求解达到最大时间步数"),
            Self::NewtonDidNotConverge {
                time,
                residual_norm,
            } => write!(
                formatter,
                "DAE 在 t={time:e} 的牛顿迭代未收敛，残差为 {residual_norm:e}"
            ),
            Self::LineSearchFailed {
                time,
                residual_norm,
            } => write!(
                formatter,
                "DAE 在 t={time:e} 的线搜索失败，残差为 {residual_norm:e}"
            ),
            Self::System(error) => write!(formatter, "DAE 系统计算失败：{error}"),
            Self::Linear(error) => write!(formatter, "DAE 线性求解失败：{error}"),
        }
    }
}
