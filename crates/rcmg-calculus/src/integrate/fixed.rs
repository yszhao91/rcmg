//! 保留原三种固定求积规则；统一有限域/预算/回调失败与Core补偿归约。
use super::IntegrationError as Error;
use core::convert::Infallible;
use rcmg_core::reduction::sum;
use rcmg_traits::DifferentiableScalar;

/// 原固定规则的选择，不包含自适应终止或误差估计。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedRule {
    /// 复合梯形；intervals须大于零。
    Trapezoidal {
        /// 等分区间数量。
        intervals: usize,
    },
    /// 复合Simpson；intervals须为正偶数。
    Simpson {
        /// 正偶数等分区间数量。
        intervals: usize,
    },
    /// 原固定五点Gauss–Legendre，准确到九次多项式（精确实数算术中）。
    GaussLegendre5,
}

// 原五点表保持；未引入另一求积后端或复制第三方实现。
const NODES: [f64; 5] = [
    -0.906_179_845_938_664,
    -0.538_469_310_105_683_1,
    0.,
    0.538_469_310_105_683_1,
    0.906_179_845_938_664,
];
const WEIGHTS: [f64; 5] = [
    0.2369268850561891,
    0.4786286704993665,
    0.5688888888888889,
    0.4786286704993665,
    0.2369268850561891,
];
const DEFAULT_EVALUATIONS: usize = 1_000_000;

/// 固定规则求积，借用可失败回调；同一正文支持原生f32/f64及拥有梯度的标量。
///
/// 输入参数单位沿调用方，结果单位为函数值单位×参数单位。
/// 固定规则没有误差估计/收敛证明，不能以成功值冒充达到指定误差。
/// 相同端点且边界微分相同的零域不求值；等当前值的活动边界仍保梯度，逆向保符号。
/// 非法分区/非有限边界在回调前拒绝；有限当前值不认证梯度精度或所有微分项可表示。
/// 累计求值数先与max_evaluations比较；回调可返回自己的取消/超时错误，原值传播。
/// 普通标量O(分区数)时间、O(1)工作内存，AD梯度存储/运算另计；不保证极端中间量可表示。
/// 函数非有限、加权下溢/溢出或结果无法表示均明确失败，不返回部分结果。
/// 样点按工作精度舍入，极窄域可有重合节点；本合同不承诺节点互异或连续误差界。
pub fn integrate_fixed_with<T, F, E>(
    mut f: F,
    a: T,
    b: T,
    rule: FixedRule,
    max_evaluations: usize,
) -> Result<T, Error<E>>
where
    T: DifferentiableScalar,
    F: FnMut(T) -> Result<T, E>,
{
    if !a.value().is_finite() || !b.value().is_finite() {
        return Err(Error::InvalidInput);
    }
    let intervals = match rule {
        FixedRule::Trapezoidal { intervals } if intervals > 0 => Some(intervals),
        FixedRule::Simpson { intervals } if intervals > 0 && intervals.is_multiple_of(2) => {
            Some(intervals)
        }
        FixedRule::GaussLegendre5 => None,
        _ => return Err(Error::InvalidInput),
    };
    if a.value() == b.value() && !(b.clone() - a.clone()).has_differentials() {
        return Ok(T::constant(0.0));
    }
    let evaluations = match intervals {
        Some(n) => n.checked_add(1).ok_or(Error::EvaluationBudget)?,
        None => 5,
    };
    if evaluations > max_evaluations {
        return Err(Error::EvaluationBudget);
    }
    if intervals.is_some_and(|n| (n as u128) > (1_u128 << T::precision_bits().min(usize::BITS))) {
        return Err(Error::RoundoffLimit);
    }
    let mid = a.clone().midpoint(b.clone());
    let length = b.clone() - a.clone();
    let half = if length.value().is_finite() {
        length.clone() * T::constant(0.5)
    } else {
        b.clone() * T::constant(0.5) - a.clone() * T::constant(0.5)
    };
    let mut index = 0;
    let mut failure = None;
    let total = sum(core::iter::from_fn(|| {
        if index == evaluations || failure.is_some() {
            return None;
        }
        let i = index;
        index += 1;
        let (point, weight) = match rule {
            FixedRule::GaussLegendre5 => (
                mid.clone() + half.clone() * T::constant(NODES[i]),
                T::constant(WEIGHTS[i]),
            ),
            FixedRule::Trapezoidal { intervals: n } | FixedRule::Simpson { intervals: n } => {
                let point = if i == 0 {
                    a.clone()
                } else if i == n {
                    b.clone()
                } else {
                    mid.clone()
                        + half.clone()
                            * (T::constant(2.) * (T::constant(i as f64) / T::constant(n as f64))
                                - T::constant(1.0))
                };
                let weight = match rule {
                    FixedRule::Trapezoidal { .. } => {
                        if i == 0 || i == n {
                            0.5
                        } else {
                            1.
                        }
                    }
                    _ => {
                        if i == 0 || i == n {
                            1.
                        } else if i.is_multiple_of(2) {
                            2.
                        } else {
                            4.
                        }
                    }
                };
                (point, T::constant(weight))
            }
        };
        if !point.value().is_finite() {
            failure = Some(Error::ArithmeticRange);
            return None;
        }
        let value = match f(point) {
            Ok(value) => value,
            Err(error) => {
                failure = Some(Error::Function(error));
                return None;
            }
        };
        if !value.value().is_finite() {
            failure = Some(Error::NonFiniteValue);
            return None;
        }
        let term = value.clone() * weight;
        if !term.value().is_finite() || (term.value() == 0.0 && value.value() != 0.0) {
            failure = Some(Error::ArithmeticRange);
            return None;
        }
        Some(term)
    }));
    if let Some(error) = failure {
        return Err(error);
    }
    if !total.value().is_finite() {
        return Err(Error::ArithmeticRange);
    }
    let divisor = match rule {
        FixedRule::Trapezoidal { intervals: n } => T::constant(n as f64),
        FixedRule::Simpson { intervals: n } => T::constant(n as f64) * T::constant(3.),
        FixedRule::GaussLegendre5 => T::constant(2.),
    };
    let mean = total.clone() / divisor;
    if !mean.value().is_finite() || (mean.value() == 0.0 && total.value() != 0.0) {
        return Err(Error::ArithmeticRange);
    }
    super::arithmetic::scale_mean(mean, length, half)
}

/// 原复合梯形规则；正分区，最多100万次求值，失败返回原IntegrationError。
/// ```
/// let value=rcmg_calculus::trapezoidal(|x|x*x,0.,1.,100).unwrap();
/// assert!((value-1./3.).abs()<1e-4);
/// ```
pub fn trapezoidal<F: Fn(f64) -> f64>(
    f: F,
    a: f64,
    b: f64,
    n: usize,
) -> Result<f64, Error<Infallible>> {
    integrate_fixed_with(
        |x| Ok(f(x)),
        a,
        b,
        FixedRule::Trapezoidal { intervals: n },
        DEFAULT_EVALUATIONS,
    )
}
/// 原复合Simpson规则；分区须为正偶数，最多100万次求值；不再以panic处理奇数。
/// ```
/// let value=rcmg_calculus::simpson(|x|x*x,0.,1.,100).unwrap();
/// assert!((value-1./3.).abs()<1e-6);
/// ```
pub fn simpson<F: Fn(f64) -> f64>(
    f: F,
    a: f64,
    b: f64,
    n: usize,
) -> Result<f64, Error<Infallible>> {
    integrate_fixed_with(
        |x| Ok(f(x)),
        a,
        b,
        FixedRule::Simpson { intervals: n },
        DEFAULT_EVALUATIONS,
    )
}
/// 原固定五点Gauss–Legendre；有限输入/回调及数值域失败明确返回，不提供误差估计。
/// ```
/// let value=rcmg_calculus::gauss_legendre_5(|x|x*x,0.,1.).unwrap();
/// assert!((value-1./3.).abs()<1e-10);
/// ```
pub fn gauss_legendre_5<F: Fn(f64) -> f64>(f: F, a: f64, b: f64) -> Result<f64, Error<Infallible>> {
    integrate_fixed_with(|x| Ok(f(x)), a, b, FixedRule::GaussLegendre5, 5)
}
