//! 圆弧显式端点唯一选择策略；point_at与完整区间证书必须共用同一plateau。
use crate::CurveControl;
use rcmg_traits::DifferentiableScalar;

pub(super) fn arc_endpoint<T: DifferentiableScalar>(parameter: T) -> Option<CurveControl> {
    let epsilon = if T::precision_bits() == f32::MANTISSA_DIGITS {
        f32::EPSILON as f64
    } else {
        f64::EPSILON
    };
    if parameter.value() <= epsilon {
        Some(CurveControl::Start)
    } else if parameter.value() >= 1.0 - epsilon {
        Some(CurveControl::End)
    } else {
        None
    }
}
