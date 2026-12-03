//! 圆弧显式端点唯一选择策略；point_at与完整区间证书必须共用同一plateau。
use crate::constraints::types::CurveControl;

pub(super) fn arc_endpoint(parameter: f32) -> Option<CurveControl> {
    if parameter <= f32::EPSILON {
        Some(CurveControl::Start)
    } else if parameter >= 1.0 - f32::EPSILON {
        Some(CurveControl::End)
    } else {
        None
    }
}
