//! 多项式与根隔离公共数据模型。

use alloc::vec::Vec;
use core::fmt;

/// 升幂系数的单变量 `f64` 多项式。
#[derive(Debug, Clone, PartialEq)]
pub struct Polynomial64 {
    coefficients: Vec<f64>,
}

impl Polynomial64 {
    /// 构造并按系数容差移除高阶零项。
    pub fn new(
        mut coefficients: Vec<f64>,
        coefficient_tolerance: f64,
    ) -> Result<Self, PolynomialError> {
        if coefficients.is_empty() || coefficients.iter().any(|value| !value.is_finite()) {
            return Err(PolynomialError::InvalidCoefficients);
        }
        if !coefficient_tolerance.is_finite() || coefficient_tolerance < 0.0 {
            return Err(PolynomialError::InvalidOptions);
        }
        let scale = coefficients
            .iter()
            .fold(0.0_f64, |value, coefficient| value.max(coefficient.abs()))
            .max(1.0);
        while coefficients.len() > 1
            && coefficients
                .last()
                .is_some_and(|value| value.abs() <= coefficient_tolerance * scale)
        {
            coefficients.pop();
        }
        Ok(Self { coefficients })
    }

    /// 返回多项式次数。
    pub fn degree(&self) -> usize {
        self.coefficients.len() - 1
    }

    /// 返回升幂系数。
    pub fn coefficients(&self) -> &[f64] {
        &self.coefficients
    }

    /// 使用 Horner 方法求值。
    pub fn evaluate(&self, parameter: f64) -> f64 {
        self.coefficients
            .iter()
            .rev()
            .fold(0.0, |value, coefficient| value * parameter + coefficient)
    }

    /// 返回当前位置的绝对值误差缩放因子。
    pub fn evaluation_scale(&self, parameter: f64) -> f64 {
        self.coefficients
            .iter()
            .rev()
            .fold(0.0, |value, coefficient| {
                value * parameter.abs() + coefficient.abs()
            })
            .max(1.0)
    }

    /// 返回导数多项式。
    pub fn derivative(&self, coefficient_tolerance: f64) -> Result<Self, PolynomialError> {
        if self.degree() == 0 {
            return Self::new(alloc::vec![0.0], coefficient_tolerance);
        }
        Self::new(
            self.coefficients
                .iter()
                .enumerate()
                .skip(1)
                .map(|(degree, coefficient)| *coefficient * degree as f64)
                .collect(),
            coefficient_tolerance,
        )
    }
}

/// 根隔离参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RootIsolationOptions {
    /// 根区间最大宽度。
    pub parameter_tolerance: f64,
    /// 求值残差的相对预算。
    pub value_tolerance: f64,
    /// 兼容的重数诊断导数简化阈值；根计数不会按此值删除系数或合并近根。
    pub coefficient_tolerance: f64,
    /// 最大区间细分深度。
    pub max_subdivisions: u16,
}

impl Default for RootIsolationOptions {
    fn default() -> Self {
        Self {
            parameter_tolerance: 1.0e-10,
            value_tolerance: 1.0e-12,
            coefficient_tolerance: 1.0e-14,
            max_subdivisions: 128,
        }
    }
}

/// 一个互异实根的隔离结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RealRootInterval {
    /// 隔离区间下界。
    pub lower: f64,
    /// 隔离区间上界。
    pub upper: f64,
    /// 区间内的根估计值。
    pub estimate: f64,
    /// 原多项式在估计值处的绝对残差。
    pub residual: f64,
    /// 基于逐阶导数残差的重数估计。
    pub multiplicity: usize,
}

/// 根隔离终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootIsolationTermination {
    /// 全部 Sturm 计数根都获得了目标宽度的区间。
    Converged,
    /// 至少一个区间到达最大细分深度。
    SubdivisionLimit,
}

/// 根隔离完整报告。
#[derive(Debug, Clone, PartialEq)]
pub struct RootIsolationReport {
    /// 按参数升序排列的互异实根。
    pub roots: Vec<RealRootInterval>,
    /// 输入区间内由 Sturm 序列计数得到的互异根数量。
    pub distinct_root_count: usize,
    /// 实际执行的区间细分次数。
    pub subdivisions: usize,
    /// 求解终止原因。
    pub termination: RootIsolationTermination,
}

/// 多项式公共算法错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolynomialError {
    /// 系数为空或包含非有限值。
    InvalidCoefficients,
    /// 区间端点非法。
    InvalidInterval,
    /// 求解参数非法。
    InvalidOptions,
    /// 算法遇到零多项式。
    ZeroPolynomial,
    /// 数值退化导致 Sturm 序列无法继续。
    DegenerateSequence,
    /// 次数、展开式容量或总运算额度不足。
    WorkLimit,
    /// 展开式运算无法在当前 f64 指数范围内保持精确符号。
    ArithmeticRange,
}

impl fmt::Display for PolynomialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidCoefficients => "多项式系数为空或包含非有限值",
            Self::InvalidInterval => "根隔离区间非法",
            Self::InvalidOptions => "根隔离参数非法",
            Self::ZeroPolynomial => "零多项式没有有限的独立根集合",
            Self::DegenerateSequence => "Sturm 序列发生数值退化",
            Self::WorkLimit => "多项式求根次数、展开容量或运算预算不足",
            Self::ArithmeticRange => "多项式展开式运算超出安全精度范围",
        };
        formatter.write_str(message)
    }
}
