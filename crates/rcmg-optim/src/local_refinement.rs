//! 小维数几何问题共享的带边界局部非线性最小二乘细化。

use core::fmt;
use rcmg_core::FloatScalar;

/// 二变量局部细化配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalRefinement2Options<T: FloatScalar> {
    /// 最大外层迭代次数。
    pub maximum_iterations: usize,
    /// 残差二范数阈值。
    pub residual_tolerance: T,
    /// 参数步长二范数阈值。
    pub step_tolerance: T,
    /// 初始 LM 对角阻尼。
    pub initial_damping: T,
    /// 二阶模型行列式容差。
    pub pivot_tolerance: T,
    /// 回溯线搜索允许的最小倍率。
    pub minimum_step_scale: T,
}

impl<T: FloatScalar> Default for LocalRefinement2Options<T> {
    fn default() -> Self {
        Self {
            maximum_iterations: 32,
            residual_tolerance: T::from_f32(1.0e-8),
            step_tolerance: T::from_f32(1.0e-10),
            initial_damping: T::from_f32(1.0e-6),
            pivot_tolerance: T::from_f32(1.0e-14),
            minimum_step_scale: T::from_f32(1.0e-6),
        }
    }
}

/// 局部细化终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRefinementTermination {
    /// 残差达到阈值。
    ResidualConverged,
    /// 参数步长达到阈值。
    StepConverged,
    /// 达到最大迭代次数。
    MaxIterations,
}

/// 二变量局部细化结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalRefinement2Result<T: FloatScalar> {
    /// 最终参数。
    pub parameters: [T; 2],
    /// 最终残差二范数。
    pub residual_norm: T,
    /// 已执行外层迭代数。
    pub iterations: usize,
    /// 终止原因。
    pub termination: LocalRefinementTermination,
}

impl<T: FloatScalar> LocalRefinement2Result<T> {
    /// 是否达到收敛条件。
    pub fn converged(&self) -> bool {
        matches!(
            self.termination,
            LocalRefinementTermination::ResidualConverged
                | LocalRefinementTermination::StepConverged
        )
    }
}

/// 局部细化问题定义或评估错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRefinementError {
    /// 边界或配置非法。
    InvalidProblem,
    /// 残差或 Jacobian 包含非有限值。
    NonFiniteEvaluation,
}

impl fmt::Display for LocalRefinementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidProblem => formatter.write_str("二维局部细化边界或配置非法"),
            Self::NonFiniteEvaluation => formatter.write_str("二维局部细化评估包含非有限值"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for LocalRefinementError {}

/// 求解带盒边界的二变量非线性最小二乘问题。
///
/// `evaluate` 返回固定维残差及逐残差的二变量 Jacobian 行。
pub fn solve_bounded_least_squares_2<T, const RESIDUALS: usize, F>(
    initial: [T; 2],
    bounds: [[T; 2]; 2],
    options: LocalRefinement2Options<T>,
    evaluate: F,
) -> Result<LocalRefinement2Result<T>, LocalRefinementError>
where
    T: FloatScalar,
    F: Fn([T; 2]) -> ([T; RESIDUALS], [[T; 2]; RESIDUALS]),
{
    if RESIDUALS == 0
        || options.maximum_iterations == 0
        || !positive_finite(options.residual_tolerance)
        || !positive_finite(options.step_tolerance)
        || !positive_finite(options.initial_damping)
        || !positive_finite(options.pivot_tolerance)
        || !positive_finite(options.minimum_step_scale)
        || bounds
            .iter()
            .any(|bound| !finite(bound[0]) || !finite(bound[1]) || bound[0] > bound[1])
    {
        return Err(LocalRefinementError::InvalidProblem);
    }
    let mut parameters = [
        initial[0].clamp(bounds[0][0], bounds[0][1]),
        initial[1].clamp(bounds[1][0], bounds[1][1]),
    ];
    let mut damping = options.initial_damping;
    for iteration in 0..options.maximum_iterations {
        let (residual, jacobian) = evaluate(parameters);
        validate(&residual, &jacobian)?;
        let residual_norm = norm(&residual);
        if residual_norm <= options.residual_tolerance {
            return Ok(LocalRefinement2Result {
                parameters,
                residual_norm,
                iterations: iteration,
                termination: LocalRefinementTermination::ResidualConverged,
            });
        }
        let (gradient, normal) = model(&residual, &jacobian);
        let a = normal[0][0] + damping;
        let b = normal[0][1];
        let c = normal[1][1] + damping;
        let determinant = a * c - b * b;
        if determinant.abs() <= options.pivot_tolerance {
            damping = damping * T::from_f32(10.0);
            continue;
        }
        let step = [
            (b * gradient[1] - c * gradient[0]) / determinant,
            (b * gradient[0] - a * gradient[1]) / determinant,
        ];
        if norm(&step) <= options.step_tolerance {
            return Ok(LocalRefinement2Result {
                parameters,
                residual_norm,
                iterations: iteration,
                termination: LocalRefinementTermination::StepConverged,
            });
        }
        let mut scale = T::from_f32(1.0);
        let mut accepted = None;
        while scale >= options.minimum_step_scale {
            let trial = [
                (parameters[0] + step[0] * scale).clamp(bounds[0][0], bounds[0][1]),
                (parameters[1] + step[1] * scale).clamp(bounds[1][0], bounds[1][1]),
            ];
            let (trial_residual, trial_jacobian) = evaluate(trial);
            validate(&trial_residual, &trial_jacobian)?;
            if norm(&trial_residual) < residual_norm {
                accepted = Some(trial);
                break;
            }
            scale = scale * T::from_f32(0.5);
        }
        if let Some(trial) = accepted {
            parameters = trial;
            damping = (damping * T::from_f32(0.25)).max(options.pivot_tolerance);
        } else {
            damping = damping * T::from_f32(10.0);
        }
    }
    let (residual, jacobian) = evaluate(parameters);
    validate(&residual, &jacobian)?;
    Ok(LocalRefinement2Result {
        parameters,
        residual_norm: norm(&residual),
        iterations: options.maximum_iterations,
        termination: LocalRefinementTermination::MaxIterations,
    })
}

/// 使用 `FloatScalar` 的公共算术原语判定 IEEE 浮点值是否有限。
///
/// `1 / 0` 构造正无穷边界；有限值的绝对值严格小于该边界，而 NaN 与
/// 正负无穷均不满足比较，因此不依赖具体的 `f32` 或 `f64` 类型。
fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::one() / T::zero()
}

fn positive_finite<T: FloatScalar>(value: T) -> bool {
    finite(value) && value > T::zero()
}
fn validate<T: FloatScalar, const N: usize>(
    residual: &[T; N],
    jacobian: &[[T; 2]; N],
) -> Result<(), LocalRefinementError> {
    if residual
        .iter()
        .chain(jacobian.iter().flatten())
        .any(|value| !finite(*value))
    {
        Err(LocalRefinementError::NonFiniteEvaluation)
    } else {
        Ok(())
    }
}
fn norm<T: FloatScalar, const N: usize>(values: &[T; N]) -> T {
    values
        .iter()
        .fold(T::zero(), |sum, value| sum + *value * *value)
        .sqrt()
}
fn model<T: FloatScalar, const N: usize>(
    residual: &[T; N],
    jacobian: &[[T; 2]; N],
) -> ([T; 2], [[T; 2]; 2]) {
    let mut gradient = [T::zero(); 2];
    let mut normal = [[T::zero(); 2]; 2];
    for row in 0..N {
        for first in 0..2 {
            gradient[first] = gradient[first] + jacobian[row][first] * residual[row];
            for second in 0..2 {
                normal[first][second] =
                    normal[first][second] + jacobian[row][first] * jacobian[row][second];
            }
        }
    }
    (gradient, normal)
}
