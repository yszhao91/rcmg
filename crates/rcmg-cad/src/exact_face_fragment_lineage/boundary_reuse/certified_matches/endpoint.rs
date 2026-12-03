//! 图端点是原生参数端口；周期接缝的同一世界点不等于同一参数端。
use crate::ExactIntersectionEdge;

/// 保留已绑定端口。只在一个端点的原几何证书命中时沿用旧吸附合同。
/// 两端均命中时不得按枚举顺序选端：完整周期的start/end可共用拓扑Vertex，
/// 但其参数分别界定首/末区间，改成同一端会把末象限错误变为跨域重叠。
pub(super) fn snap_to_graph_endpoint(
    edge: &ExactIntersectionEdge,
    parameter: f32,
    tolerance: f32,
) -> f32 {
    let (start, end) = edge.parameter_range;
    if parameter == start || parameter == end {
        return parameter;
    }
    let point = edge.curve.evaluate(parameter);
    let near_start = (point - edge.curve.evaluate(start)).length() <= tolerance;
    let near_end = (point - edge.curve.evaluate(end)).length() <= tolerance;
    match (near_start, near_end) {
        (true, false) => start,
        (false, true) => end,
        // 没有唯一端口资格时保留原证书的参数，不猜中点、最近参数或放宽容差。
        _ => parameter,
    }
}
