//! 圆弧显式端点唯一选择策略；point_at与完整区间证书必须共用同一plateau。
use crate::CurveControl;
use rcmg_core::FloatScalar;

pub(super) fn arc_endpoint<T: FloatScalar>(parameter: T) -> Option<CurveControl> {
    if parameter <= T::EPSILON {
        Some(CurveControl::Start)
    } else if parameter >= T::ONE - T::EPSILON {
        Some(CurveControl::End)
    } else {
        None
    }
}
