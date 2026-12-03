//! 统一、可诊断的动态维有限差分 Jacobian。

use alloc::vec::Vec;
use core::{convert::Infallible, fmt};

use rcmg_linalg::{DenseMatrix, DenseVector};
mod step;
use step::{central_derivative, perturbation};

/// 有限差分格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FiniteDifferenceScheme {
    /// 单侧前向差分，每列只增加一次函数评估。
    Forward,
    /// 二阶中心差分，每列需要两次函数评估。
    Central,
}

/// 有限差分参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FiniteDifferenceOptions {
    /// 不随变量尺度变化的最小步长。
    pub absolute_step: f64,
    /// 相对于变量绝对值的步长。
    pub relative_step: f64,
    /// 差分格式。
    pub scheme: FiniteDifferenceScheme,
}

impl Default for FiniteDifferenceOptions {
    fn default() -> Self {
        Self {
            absolute_step: f64::EPSILON.sqrt(),
            relative_step: f64::EPSILON.sqrt(),
            scheme: FiniteDifferenceScheme::Central,
        }
    }
}

/// 有限差分评估结果。
#[derive(Debug, Clone, PartialEq)]
pub struct FiniteDifferenceReport {
    /// 基准点处的函数值。
    pub values: DenseVector,
    /// 稠密 Jacobian。
    pub jacobian: DenseMatrix,
    /// 包含基准点在内的函数评估次数。
    pub function_evaluations: usize,
    /// 实际使用的差分格式。
    pub scheme: FiniteDifferenceScheme,
}

/// 有限差分数值错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FiniteDifferenceError {
    /// 输入点包含 NaN 或无穷值。
    NonFiniteInput,
    /// 参数包含非法步长。
    InvalidOptions,
    /// 输出值包含 NaN 或无穷值。
    NonFiniteOutput,
    /// 扰动后函数输出维数发生变化。
    OutputDimensionChanged,
    /// 浮点舍入导致扰动点等于原始点。
    StepUnderflow,
    /// 扰动点或实际步长超出有限浮点范围。
    StepOverflow,
}

impl fmt::Display for FiniteDifferenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::NonFiniteInput => "有限差分输入包含非有限值",
            Self::InvalidOptions => "有限差分步长参数非法",
            Self::NonFiniteOutput => "有限差分函数输出包含非有限值",
            Self::OutputDimensionChanged => "有限差分扰动后函数输出维数发生变化",
            Self::StepUnderflow => "有限差分步长小于当前浮点分辨率",
            Self::StepOverflow => "有限差分扰动点或步长超出浮点范围",
        };
        formatter.write_str(message)
    }
}

/// 可失败函数评估与有限差分错误的组合。
#[derive(Debug, Clone, PartialEq)]
pub enum FiniteDifferenceEvaluationError<E> {
    /// 领域函数返回的错误。
    Evaluation(E),
    /// 差分装配错误。
    FiniteDifference(FiniteDifferenceError),
}

/// 计算不可失败向量函数的有限差分 Jacobian。
pub fn finite_difference_jacobian<F>(
    point: &[f64],
    mut function: F,
    options: FiniteDifferenceOptions,
) -> Result<FiniteDifferenceReport, FiniteDifferenceError>
where
    F: FnMut(&[f64]) -> Vec<f64>,
{
    match try_finite_difference_jacobian(
        point,
        |values| Ok::<_, Infallible>(function(values)),
        options,
    ) {
        Ok(report) => Ok(report),
        Err(FiniteDifferenceEvaluationError::FiniteDifference(error)) => Err(error),
        Err(FiniteDifferenceEvaluationError::Evaluation(error)) => match error {},
    }
}

/// 计算可失败向量函数的有限差分 Jacobian。
pub fn try_finite_difference_jacobian<F, E>(
    point: &[f64],
    mut function: F,
    options: FiniteDifferenceOptions,
) -> Result<FiniteDifferenceReport, FiniteDifferenceEvaluationError<E>>
where
    F: FnMut(&[f64]) -> Result<Vec<f64>, E>,
{
    validate(point, options).map_err(FiniteDifferenceEvaluationError::FiniteDifference)?;
    let base = function(point).map_err(FiniteDifferenceEvaluationError::Evaluation)?;
    validate_output(&base).map_err(FiniteDifferenceEvaluationError::FiniteDifference)?;
    let rows = base.len();
    let columns = point.len();
    let mut data = alloc::vec![0.0; rows.saturating_mul(columns)];
    let mut evaluations = 1;
    for column in 0..columns {
        let step = options
            .absolute_step
            .max(options.relative_step * point[column].abs());
        let mut positive_point = point.to_vec();
        let (positive_value, positive_step) = perturbation(point[column], step)
            .map_err(FiniteDifferenceEvaluationError::FiniteDifference)?;
        positive_point[column] = positive_value;
        let positive =
            function(&positive_point).map_err(FiniteDifferenceEvaluationError::Evaluation)?;
        check_dimension_and_values(&positive, rows)
            .map_err(FiniteDifferenceEvaluationError::FiniteDifference)?;
        evaluations += 1;
        match options.scheme {
            FiniteDifferenceScheme::Forward => {
                for row in 0..rows {
                    data[row * columns + column] = (positive[row] - base[row]) / positive_step;
                }
            }
            FiniteDifferenceScheme::Central => {
                let mut negative_point = point.to_vec();
                let (negative_value, negative_step) = perturbation(point[column], -step)
                    .map_err(FiniteDifferenceEvaluationError::FiniteDifference)?;
                negative_point[column] = negative_value;
                let negative = function(&negative_point)
                    .map_err(FiniteDifferenceEvaluationError::Evaluation)?;
                check_dimension_and_values(&negative, rows)
                    .map_err(FiniteDifferenceEvaluationError::FiniteDifference)?;
                evaluations += 1;
                for row in 0..rows {
                    data[row * columns + column] = central_derivative(
                        base[row],
                        positive[row],
                        negative[row],
                        positive_step,
                        negative_step,
                    );
                }
            }
        }
    }
    Ok(FiniteDifferenceReport {
        values: DenseVector::new(base).map_err(|_| {
            FiniteDifferenceEvaluationError::FiniteDifference(
                FiniteDifferenceError::NonFiniteOutput,
            )
        })?,
        jacobian: DenseMatrix::new(rows, columns, data).map_err(|_| {
            FiniteDifferenceEvaluationError::FiniteDifference(
                FiniteDifferenceError::NonFiniteOutput,
            )
        })?,
        function_evaluations: evaluations,
        scheme: options.scheme,
    })
}

fn validate(point: &[f64], options: FiniteDifferenceOptions) -> Result<(), FiniteDifferenceError> {
    if point.iter().any(|value| !value.is_finite()) {
        return Err(FiniteDifferenceError::NonFiniteInput);
    }
    if !options.absolute_step.is_finite()
        || options.absolute_step <= 0.0
        || !options.relative_step.is_finite()
        || options.relative_step < 0.0
    {
        return Err(FiniteDifferenceError::InvalidOptions);
    }
    Ok(())
}

fn validate_output(values: &[f64]) -> Result<(), FiniteDifferenceError> {
    if values.iter().any(|value| !value.is_finite()) {
        Err(FiniteDifferenceError::NonFiniteOutput)
    } else {
        Ok(())
    }
}

fn check_dimension_and_values(
    values: &[f64],
    expected: usize,
) -> Result<(), FiniteDifferenceError> {
    if values.len() != expected {
        return Err(FiniteDifferenceError::OutputDimensionChanged);
    }
    validate_output(values)
}
