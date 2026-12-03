//! 精确曲面参数域共享的周期展开与点线距离工具。

use rcmg_core::XYZ;

/// 将周期参数移动到最接近参考参数的副本；非周期参数保持不变。
pub(crate) fn unwrap_periodic_near(value: f32, reference: f32, period: f32) -> f32 {
    if period.is_finite() && period > 0.0 {
        value + ((reference - value) / period).round() * period
    } else {
        value
    }
}

/// 参数曲线中点相对于端点弦的周期感知偏差。
pub(crate) fn periodic_uv_error(
    mut middle: [f32; 2],
    start: [f32; 2],
    mut end: [f32; 2],
    period: f32,
) -> f32 {
    end[0] = unwrap_periodic_near(end[0], start[0], period);
    middle[0] = unwrap_periodic_near(middle[0], (start[0] + end[0]) * 0.5, period);
    point_segment_distance2(middle, start, end)
}

/// 二维点到有限线段的距离。
pub(crate) fn point_segment_distance2(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let edge = [end[0] - start[0], end[1] - start[1]];
    let length = edge[0] * edge[0] + edge[1] * edge[1];
    let parameter = if length <= 0.0 {
        0.0
    } else {
        (((point[0] - start[0]) * edge[0] + (point[1] - start[1]) * edge[1]) / length)
            .clamp(0.0, 1.0)
    };
    ((point[0] - start[0] - edge[0] * parameter).powi(2)
        + (point[1] - start[1] - edge[1] * parameter).powi(2))
    .sqrt()
}

/// 三维点到有限线段的距离。
pub(crate) fn point_segment_distance3(point: XYZ<f32>, start: XYZ<f32>, end: XYZ<f32>) -> f32 {
    let edge = end - start;
    let length = edge.dot(edge);
    let parameter = if length <= 0.0 {
        0.0
    } else {
        ((point - start).dot(edge) / length).clamp(0.0, 1.0)
    };
    (point - (start + edge * parameter)).length()
}
