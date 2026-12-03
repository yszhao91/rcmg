use core::fmt;

/// 行主序有界线性互补问题 `w = Aλ + b`。
///
/// 每个分量满足：位于下界时 `w>=0`，位于上界时 `w<=0`，位于区间内部时
/// `w=0`。普通 LCP 使用下界零、上界正无穷。
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedLcpProblem {
    dimension: usize,
    matrix: Vec<f64>,
    bias: Vec<f64>,
    lower_bounds: Vec<f64>,
    upper_bounds: Vec<f64>,
}

impl BoundedLcpProblem {
    /// 从行主序矩阵、偏置和逐分量边界构造问题。
    pub fn new(
        dimension: usize,
        matrix: Vec<f64>,
        bias: Vec<f64>,
        lower_bounds: Vec<f64>,
        upper_bounds: Vec<f64>,
    ) -> Result<Self, BoundedLcpError> {
        if dimension == 0
            || dimension.checked_mul(dimension) != Some(matrix.len())
            || bias.len() != dimension
            || lower_bounds.len() != dimension
            || upper_bounds.len() != dimension
        {
            return Err(BoundedLcpError::DimensionMismatch);
        }
        if matrix.iter().chain(&bias).any(|value| !value.is_finite())
            || lower_bounds
                .iter()
                .any(|value| value.is_nan() || *value == f64::INFINITY)
            || upper_bounds
                .iter()
                .any(|value| value.is_nan() || *value == f64::NEG_INFINITY)
            || lower_bounds
                .iter()
                .zip(&upper_bounds)
                .any(|(lower, upper)| lower > upper)
        {
            return Err(BoundedLcpError::InvalidInput);
        }
        Ok(Self {
            dimension,
            matrix,
            bias,
            lower_bounds,
            upper_bounds,
        })
    }

    /// 返回问题维数。
    pub fn dimension(&self) -> usize {
        self.dimension
    }
    /// 返回行主序系统矩阵。
    pub fn matrix(&self) -> &[f64] {
        &self.matrix
    }
    /// 返回偏置向量。
    pub fn bias(&self) -> &[f64] {
        &self.bias
    }
    /// 返回逐分量下界。
    pub fn lower_bounds(&self) -> &[f64] {
        &self.lower_bounds
    }
    /// 返回逐分量上界。
    pub fn upper_bounds(&self) -> &[f64] {
        &self.upper_bounds
    }
}

/// 投影 Gauss-Seidel 配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedGaussSeidelOptions {
    /// 最大扫描次数。
    pub maximum_iterations: usize,
    /// 互补残差容差。
    pub tolerance: f64,
    /// 松弛因子，必须位于 `(0,2)`。
    pub relaxation: f64,
    /// 允许的最小正对角元。
    pub diagonal_tolerance: f64,
}

impl Default for ProjectedGaussSeidelOptions {
    fn default() -> Self {
        Self {
            maximum_iterations: 128,
            tolerance: 1.0e-9,
            relaxation: 1.0,
            diagonal_tolerance: 1.0e-14,
        }
    }
}

/// 有界 LCP 求解结果和收敛诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedLcpSolution {
    /// 互补变量。
    pub variables: Vec<f64>,
    /// 最终 `w=Aλ+b`。
    pub residual: Vec<f64>,
    /// 实际扫描次数。
    pub iterations: usize,
    /// 是否达到请求容差。
    pub converged: bool,
    /// 最大有界互补违约量。
    pub complementarity_violation: f64,
}

/// 有界 LCP 定义或求解错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedLcpError {
    /// 矩阵、偏置、边界或热启动维数不一致。
    DimensionMismatch,
    /// 输入包含非法边界、NaN 或无穷矩阵值。
    InvalidInput,
    /// 求解配置非法。
    InvalidOptions,
    /// 系统存在非正或过小对角元。
    InvalidDiagonal { index: usize },
}

impl fmt::Display for BoundedLcpError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch => formatter.write_str("有界 LCP 维数不一致"),
            Self::InvalidInput => formatter.write_str("有界 LCP 输入非法"),
            Self::InvalidOptions => formatter.write_str("投影 Gauss-Seidel 配置非法"),
            Self::InvalidDiagonal { index } => {
                write!(formatter, "有界 LCP 的第 {index} 个对角元非正或过小")
            }
        }
    }
}
