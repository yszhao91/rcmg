//! 单一自适应Simpson内核；误差是启发式估计，耗尽/不可细分绝不返回成功。
use alloc::vec;
use rcmg_core::FloatScalar;

/// 参数单位与调用方一致；绝对误差单位为被积函数单位×参数单位。
#[derive(Clone, Copy, Debug)]
pub struct IntegrationOptions<T> {
    /// 要求的全域绝对误差估计阈值，有限正数。
    pub absolute_error: T,
    /// 最大函数求值数，包括首次端点和中点。
    pub max_evaluations: usize,
    /// 最大区间二分层数，0只允许根面板误差检查。
    pub max_depth: u32,
}
/// 积分结果及实际工作；不是区间认证的严格误差上界。
#[derive(Clone, Copy, Debug)]
pub struct IntegrationReport<T> {
    /// 沿输入方向的积分值。
    pub value: T,
    /// 各接受面板局部误差估计之和。
    pub estimated_error: T,
    /// 实际函数求值次数。
    pub evaluations: usize,
}
/// 明确区分非法输入、函数失败、数值域和终止。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntegrationError<E> {
    /// 参数、分区数或误差目标不合法。
    InvalidInput,
    /// 回调失败，保留原始错误。
    Function(E),
    /// 回调返回非有限值。
    NonFiniteValue,
    /// 运算溢出或非零加权量/结果下溢，无法可靠表示。
    ArithmeticRange,
    /// 函数求值预算不足。
    EvaluationBudget,
    /// 误差目标未达到且已到深度限制。
    DepthLimit,
    /// 参数中点无法继续在输入标量中表示。
    RoundoffLimit,
}

impl<E: core::fmt::Display> core::fmt::Display for IntegrationError<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use IntegrationError::*;
        match self {
            Function(error) => write!(f, "积分回调失败: {error}"),
            InvalidInput => f.write_str("积分参数/误差目标无效"),
            NonFiniteValue => f.write_str("积分回调返回非有限数"),
            ArithmeticRange => f.write_str("积分运算超出可表示范围"),
            EvaluationBudget => f.write_str("积分函数求值预算不足或耗尽"),
            DepthLimit => f.write_str("积分尚未收敛，细分深度耗尽"),
            RoundoffLimit => f.write_str("积分参数无法继续细分"),
        }
    }
}
impl<E: core::error::Error + 'static> core::error::Error for IntegrationError<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        if let Self::Function(error) = self {
            Some(error)
        } else {
            None
        }
    }
}

struct Panel<T> {
    a: T,
    b: T,
    fa: T,
    fm: T,
    fb: T,
    whole: T,
    tolerance: T,
    depth: u32,
}
fn midpoint<T: FloatScalar + Into<f64>>(a: T, b: T) -> T {
    T::from_f64(a.into().midpoint(b.into()))
}
fn simpson<T: FloatScalar>(a: T, b: T, fa: T, fm: T, fb: T) -> T {
    // 加权后求和，避免函数值先加四倍造成不必要的溢出。
    (b - a) * (fa / T::from_f64(6.) + fm * T::from_f64(2. / 3.) + fb / T::from_f64(6.))
}
/// 以原标量f32/f64计算，借用回调；零长度不求值，逆向参数保留积分符号。
/// 内部只保存深度优先待处理面板，求值总量与深度显式有界；不吞回调或终止错误。
///
/// ```
/// use rcmg_calculus::integrate::{adaptive_simpson_with, IntegrationOptions};
/// let report = adaptive_simpson_with(
///     |x: f64| Ok::<_, core::convert::Infallible>(x*x), 0., 1.,
///     IntegrationOptions { absolute_error: 1e-10, max_evaluations: 1000, max_depth: 20 }
/// ).unwrap();
/// assert!((report.value - 1./3.).abs() < 1e-10);
/// ```
pub fn adaptive_simpson_with<T, F, E>(
    mut f: F,
    a: T,
    b: T,
    options: IntegrationOptions<T>,
) -> Result<IntegrationReport<T>, IntegrationError<E>>
where
    T: FloatScalar + Into<f64>,
    F: FnMut(T) -> Result<T, E>,
{
    use IntegrationError::*;
    if !a.into().is_finite()
        || !b.into().is_finite()
        || !options.absolute_error.into().is_finite()
        || options.absolute_error <= T::zero()
        || options.max_depth > 64
    {
        return Err(InvalidInput);
    }
    if a == b {
        return Ok(IntegrationReport {
            value: T::zero(),
            estimated_error: T::zero(),
            evaluations: 0,
        });
    }
    let mut evaluations = 0;
    let mut sample = |x| {
        if evaluations == options.max_evaluations {
            return Err(EvaluationBudget);
        }
        evaluations += 1;
        let v = f(x).map_err(Function)?;
        if !v.into().is_finite() {
            return Err(NonFiniteValue);
        }
        Ok(v)
    };
    let mid = midpoint(a, b);
    if mid == a || mid == b {
        return Err(RoundoffLimit);
    }
    let (fa, fm, fb) = (sample(a)?, sample(mid)?, sample(b)?);
    let whole = simpson(a, b, fa, fm, fb);
    if !whole.into().is_finite() {
        return Err(ArithmeticRange);
    }
    let mut pending = vec![Panel {
        a,
        b,
        fa,
        fm,
        fb,
        whole,
        tolerance: options.absolute_error,
        depth: 0,
    }];
    let (mut sum, mut error) = (T::zero(), T::zero());
    while let Some(p) = pending.pop() {
        let m = midpoint(p.a, p.b);
        let (l, r) = (midpoint(p.a, m), midpoint(m, p.b));
        if l == p.a || l == m || r == m || r == p.b {
            return Err(RoundoffLimit);
        }
        let (fl, fr) = (sample(l)?, sample(r)?);
        let left = simpson(p.a, m, p.fa, fl, p.fm);
        let right = simpson(m, p.b, p.fm, fr, p.fb);
        let joined = left + right;
        let correction = (joined - p.whole) / T::from_f64(15.);
        if !joined.into().is_finite() || !correction.into().is_finite() {
            return Err(ArithmeticRange);
        }
        if correction.abs() <= p.tolerance {
            sum = sum + joined + correction;
            error = error + correction.abs();
            if !sum.into().is_finite() || !error.into().is_finite() {
                return Err(ArithmeticRange);
            }
        } else {
            if p.depth == options.max_depth {
                return Err(DepthLimit);
            }
            let tolerance = p.tolerance / T::from_f64(2.);
            if tolerance == T::zero() {
                return Err(RoundoffLimit);
            }
            pending.push(Panel {
                a: m,
                b: p.b,
                fa: p.fm,
                fm: fr,
                fb: p.fb,
                whole: right,
                tolerance,
                depth: p.depth + 1,
            });
            pending.push(Panel {
                a: p.a,
                b: m,
                fa: p.fa,
                fm: fl,
                fb: p.fm,
                whole: left,
                tolerance,
                depth: p.depth + 1,
            });
        }
    }
    Ok(IntegrationReport {
        value: sum,
        estimated_error: error,
        evaluations,
    })
}

/// 自适应辛普森积分
///
/// 根据误差估计自动调整步长
///
/// 返回Result，预算/细分耗尽不返回近似成功值。需要控制工作量与诊断时使用
/// `adaptive_simpson_with`。误差为Simpson局部估计，不是认证区间上界。
pub fn adaptive_simpson<F>(
    f: F,
    a: f64,
    b: f64,
    epsilon: f64,
) -> Result<f64, IntegrationError<core::convert::Infallible>>
where
    F: Fn(f64) -> f64,
{
    adaptive_simpson_with(
        |x| Ok(f(x)),
        a,
        b,
        IntegrationOptions {
            absolute_error: epsilon,
            max_evaluations: 1_000_000,
            max_depth: 32,
        },
    )
    .map(|report| report.value)
}
