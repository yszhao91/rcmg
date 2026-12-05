//! 精确曲面参数域共享的周期展开与点线距离工具。

use rcmg_core::{FloatScalar, XYZ};
use rcmg_geometry::{Point2, Point3, Segment2, Segment3};

/// 将周期参数移动到最接近参考参数的副本；非周期参数保持不变。
pub(crate) fn unwrap_periodic_near<T: FloatScalar>(value: T, reference: T, period: T) -> T {
    if period.abs() < T::ONE / T::ZERO && period > T::ZERO {
        value + ((reference - value) / period).round() * period
    } else {
        value
    }
}

/// 参数曲线中点相对于端点弦的周期感知偏差。
pub(crate) fn periodic_uv_error<T: FloatScalar>(
    mut middle: [T; 2],
    start: [T; 2],
    mut end: [T; 2],
    period: T,
) -> T {
    end[0] = unwrap_periodic_near(end[0], start[0], period);
    middle[0] = unwrap_periodic_near(middle[0], (start[0] + end[0]) * T::from_f32(0.5), period);
    point_segment_distance2(middle, start, end)
}

/// 二维点到有限线段的距离。
pub(crate) fn point_segment_distance2<T: FloatScalar>(
    point: [T; 2],
    start: [T; 2],
    end: [T; 2],
) -> T {
    Segment2::new(Point2::new(start[0], start[1]), Point2::new(end[0], end[1]))
        .distance_to_point(&Point2::new(point[0], point[1]))
}

/// 三维点到有限线段的距离，消费Geometry唯一投影核。
pub(crate) fn point_segment_distance3<T: FloatScalar>(
    point: XYZ<T>,
    start: XYZ<T>,
    end: XYZ<T>,
) -> T {
    Segment3::new(
        Point3::new(start.x, start.y, start.z),
        Point3::new(end.x, end.y, end.z),
    )
    .distance_to_point(&Point3::new(point.x, point.y, point.z))
}
