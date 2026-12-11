//! 几何只投影原生参数速度；固定求积、预算和失败由Calculus唯一Owner处理。
use crate::CurveJet;
use rcmg_calculus::{FixedRule, integrate::IntegrationError, integrate_fixed_with};
use rcmg_traits::DifferentiableScalar;

/// 有界固定规则弧长估计，单位m，无误差估计或全局精度证书。
/// 输入Jet.first必须是m/原生参数单位，不能传单位切向；反向域取相同正弧长。
/// AD保留作者/参数/域端点的微分，回调失败/取消原样传播。标量梯度空间另计。
pub fn fixed_curve_length_with<T: DifferentiableScalar, E>(
    range: (T, T),
    rule: FixedRule,
    maximum_evaluations: usize,
    mut sample: impl FnMut(T) -> Result<CurveJet<T>, E>,
) -> Result<T, IntegrationError<E>> {
    let (a, b) = if range.0.value() <= range.1.value() {
        range
    } else {
        (range.1, range.0)
    };
    integrate_fixed_with(
        |t| {
            let first = sample(t)?.first;
            Ok(rcmg_core::reduction::norm(
                [first.x, first.y, first.z].into_iter(),
            ))
        },
        a,
        b,
        rule,
        maximum_evaluations,
    )
}
