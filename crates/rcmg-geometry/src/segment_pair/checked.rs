//! 复用同一最近点执行体，以已有向外区间验证有限 f64 的实际数值资格。

use core::fmt;
use rcmg_core::XYZ;
use rcmg_scalar::{Interval64, Tolerance};

use super::{SegmentClosestPair, certificate, closest_segment_pair};

/// 可靠最近点计算未满足输入、数值表示或调用方精度要求。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentPairError {
    /// 输入含 NaN 或无穷，尚未进行几何运算。
    NonFiniteInput,
    /// 差向量、平方量、区间或预算溢出/下溢，不能签发证书。
    NumericRange,
    /// 距离区间或坐标舍入界超出传入容差；不静默近似成功。
    PrecisionNotMet,
}

impl fmt::Display for SegmentPairError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::NonFiniteInput => "线段端点必须是有限数",
            Self::NumericRange => "线段最近点数值域不可表示",
            Self::PrecisionNotMet => "线段最近点误差未满足调用方容差",
        })
    }
}

/// 最近点及真实最小平方距离的保守区间，不是精确拓扑判定。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckedSegmentPair {
    /// 唯一公共核计算的参数、原坐标点及近似平方距离。
    pub pair: SegmentClosestPair<f64>,
    /// 包含数学上真实最小平方距离，单位为长度平方。
    pub minimum_squared_distance: Interval64,
    /// 返回点相对其精确参数凸组合的最大单坐标舍入误差界。
    pub point_coordinate_error: f64,
}

/// 检查有限 f64 线段，精确零长度按点处理，不接受无限射线。
///
/// 原生核只执行一次，随后复用 `Interval64` 对凸距离目标给出保守上下界。
/// 区间宽度不得超过 `absolute² + relative*upper`（平方长度），返回点的
/// 坐标舍入界不得超过 `absolute + relative*max_abs_coordinate`。
/// angular/parametric 不被误用作长度退化阈值。本接口不认证参数唯一或点的
/// 拓扑归属；近乎平行、巨偏移、极小/极大尺度可 typed 拒绝，未承诺全 f64。
/// 无迭代及堆分配；区间证书的额外 CPU 成本须按真实消费者另测。
pub fn closest_segment_pair_checked(
    first_start: XYZ<f64>,
    first_end: XYZ<f64>,
    second_start: XYZ<f64>,
    second_end: XYZ<f64>,
    tolerance: Tolerance,
) -> Result<CheckedSegmentPair, SegmentPairError> {
    let endpoints = [first_start, first_end, second_start, second_end];
    if !endpoints.iter().copied().all(finite) {
        return Err(SegmentPairError::NonFiniteInput);
    }
    let pair = closest_segment_pair(first_start, first_end, second_start, second_end);
    if !pair
        .parameters
        .iter()
        .all(|t| t.is_finite() && (0.0..=1.0).contains(t))
        || !pair.points.iter().copied().all(finite)
        || !pair.squared_distance.is_finite()
    {
        return Err(SegmentPairError::NumericRange);
    }
    let (range, point_error) = certificate::bound(endpoints, &pair)?;
    let scale = endpoints
        .iter()
        .flat_map(|p| [p.x.abs(), p.y.abs(), p.z.abs()])
        .fold(0.0, f64::max);
    // 预算本身也向外包围，比较宽度上界与预算下界，避免一舍入ulp的误放行。
    // 坐标界采用同一策略；不使用普通浮点threshold或width作为严格证书门禁。
    let point = |value| Interval64::point(value).map_err(|_| SegmentPairError::NumericRange);
    let absolute = point(tolerance.absolute())?;
    let relative = point(tolerance.relative())?;
    let budget = absolute.square() + relative * point(range.upper())?;
    let coordinate_budget = absolute + relative * point(scale)?;
    let width = point(range.upper())? - point(range.lower())?;
    if ![
        budget.lower(),
        budget.upper(),
        coordinate_budget.lower(),
        coordinate_budget.upper(),
        width.upper(),
    ]
    .iter()
    .all(|value| value.is_finite())
        || budget.lower() <= 0.0
        || coordinate_budget.lower() <= 0.0
    {
        return Err(SegmentPairError::NumericRange);
    }
    if width.upper() > budget.lower() || point_error > coordinate_budget.lower() {
        return Err(SegmentPairError::PrecisionNotMet);
    }
    Ok(CheckedSegmentPair {
        pair,
        minimum_squared_distance: range,
        point_coordinate_error: point_error,
    })
}

fn finite(value: XYZ<f64>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
