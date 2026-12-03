//! 周期参数面对齐、包围盒筛选与二维线段交点谓词。

pub(super) fn align_periodic(
    first_start: [f32; 2],
    first_end: [f32; 2],
    mut second_start: [f32; 2],
    mut second_end: [f32; 2],
    period: f32,
) -> ([f32; 2], [f32; 2]) {
    if period.is_finite() && period > 0.0 {
        let first_center = (first_start[0] + first_end[0]) * 0.5;
        let second_center = (second_start[0] + second_end[0]) * 0.5;
        let shift = ((first_center - second_center) / period).round() * period;
        second_start[0] += shift;
        second_end[0] += shift;
    }
    (second_start, second_end)
}

pub(super) fn bounds_overlap(
    first_start: [f32; 2],
    first_end: [f32; 2],
    second_start: [f32; 2],
    second_end: [f32; 2],
    tolerance: f32,
) -> bool {
    let first_min = [first_start[0].min(first_end[0]), first_start[1].min(first_end[1])];
    let first_max = [first_start[0].max(first_end[0]), first_start[1].max(first_end[1])];
    let second_min = [second_start[0].min(second_end[0]), second_start[1].min(second_end[1])];
    let second_max = [second_start[0].max(second_end[0]), second_start[1].max(second_end[1])];
    first_min[0] <= second_max[0] + tolerance
        && second_min[0] <= first_max[0] + tolerance
        && first_min[1] <= second_max[1] + tolerance
        && second_min[1] <= first_max[1] + tolerance
}

pub(super) fn segment_crossing(
    first_start: [f32; 2],
    first_end: [f32; 2],
    second_start: [f32; 2],
    second_end: [f32; 2],
) -> Option<(f32, f32)> {
    let first = [
        (first_end[0] - first_start[0]) as f64,
        (first_end[1] - first_start[1]) as f64,
    ];
    let second = [
        (second_end[0] - second_start[0]) as f64,
        (second_end[1] - second_start[1]) as f64,
    ];
    let offset = [
        (second_start[0] - first_start[0]) as f64,
        (second_start[1] - first_start[1]) as f64,
    ];
    let denominator = cross(first, second);
    let scale = (length(first) * length(second)).max(1.0);
    if denominator.abs() <= f64::EPSILON * scale * 32.0 {
        return None;
    }
    let first_parameter = cross(offset, second) / denominator;
    let second_parameter = cross(offset, first) / denominator;
    let epsilon = f32::EPSILON as f64 * 32.0;
    if first_parameter >= -epsilon
        && first_parameter <= 1.0 + epsilon
        && second_parameter >= -epsilon
        && second_parameter <= 1.0 + epsilon
    {
        Some((
            first_parameter.clamp(0.0, 1.0) as f32,
            second_parameter.clamp(0.0, 1.0) as f32,
        ))
    } else {
        None
    }
}

/// 返回两条近共线或 T 型相接线段的端点投影候选。
///
/// 这里只生成二维参数种子；调用方仍必须用三维曲线精化证明真实交汇。
pub(super) fn segment_endpoint_contacts(
    first_start: [f32; 2],
    first_end: [f32; 2],
    second_start: [f32; 2],
    second_end: [f32; 2],
    tolerance: f32,
) -> [Option<(f32, f32)>; 4] {
    // 具有正长度的共线重叠不是离散交点。曲线级端点已经由全局三维端点阶段
    // 提升为切点；若在这里返回每个采样段端点，会把离散密度错误地写入拓扑。
    if collinear_overlap(
        first_start,
        first_end,
        second_start,
        second_end,
        tolerance,
    ) {
        return [None; 4];
    }
    [
        point_on_segment(second_start, first_start, first_end, tolerance)
            .map(|first| (first, 0.0)),
        point_on_segment(second_end, first_start, first_end, tolerance)
            .map(|first| (first, 1.0)),
        point_on_segment(first_start, second_start, second_end, tolerance)
            .map(|second| (0.0, second)),
        point_on_segment(first_end, second_start, second_end, tolerance)
            .map(|second| (1.0, second)),
    ]
}

fn collinear_overlap(
    first_start: [f32; 2],
    first_end: [f32; 2],
    second_start: [f32; 2],
    second_end: [f32; 2],
    tolerance: f32,
) -> bool {
    let direction = [
        (first_end[0] - first_start[0]) as f64,
        (first_end[1] - first_start[1]) as f64,
    ];
    let length = length(direction);
    if length <= f64::EPSILON {
        return false;
    }
    let signed_distance = |point: [f32; 2]| {
        cross(
            direction,
            [
                (point[0] - first_start[0]) as f64,
                (point[1] - first_start[1]) as f64,
            ],
        )
        .abs()
            / length
    };
    if signed_distance(second_start) > tolerance as f64
        || signed_distance(second_end) > tolerance as f64
    {
        return false;
    }
    let denominator = length * length;
    let project = |point: [f32; 2]| {
        let offset = [
            (point[0] - first_start[0]) as f64,
            (point[1] - first_start[1]) as f64,
        ];
        (offset[0] * direction[0] + offset[1] * direction[1]) / denominator
    };
    let second_first = project(second_start);
    let second_last = project(second_end);
    let overlap_start = 0.0_f64.max(second_first.min(second_last));
    let overlap_end = 1.0_f64.min(second_first.max(second_last));
    (overlap_end - overlap_start) * length >= -(tolerance as f64)
}

fn point_on_segment(
    point: [f32; 2],
    start: [f32; 2],
    end: [f32; 2],
    tolerance: f32,
) -> Option<f32> {
    let direction = [
        (end[0] - start[0]) as f64,
        (end[1] - start[1]) as f64,
    ];
    let offset = [
        (point[0] - start[0]) as f64,
        (point[1] - start[1]) as f64,
    ];
    let denominator = direction[0] * direction[0] + direction[1] * direction[1];
    if !denominator.is_finite() || denominator <= f64::EPSILON {
        return None;
    }
    let parameter = (offset[0] * direction[0] + offset[1] * direction[1]) / denominator;
    let parameter_slack = tolerance as f64 / denominator.sqrt() + f32::EPSILON as f64 * 32.0;
    if parameter < -parameter_slack || parameter > 1.0 + parameter_slack {
        return None;
    }
    let clamped = parameter.clamp(0.0, 1.0);
    let residual = [
        offset[0] - direction[0] * clamped,
        offset[1] - direction[1] * clamped,
    ];
    (length(residual) <= tolerance as f64).then_some(clamped as f32)
}

fn cross(first: [f64; 2], second: [f64; 2]) -> f64 {
    first[0] * second[1] - first[1] * second[0]
}

fn length(value: [f64; 2]) -> f64 {
    value[0].hypot(value[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collinear_overlap_does_not_emit_sampling_density_contacts() {
        let contacts = segment_endpoint_contacts(
            [0.0, 0.0],
            [10.0, 0.0],
            [2.0, 0.0],
            [8.0, 0.0],
            1.0e-6,
        );
        assert_eq!(contacts, [None; 4]);
    }

    #[test]
    fn isolated_t_contact_is_preserved() {
        let contacts = segment_endpoint_contacts(
            [0.0, 0.0],
            [10.0, 0.0],
            [5.0, 0.0],
            [5.0, 2.0],
            1.0e-6,
        );
        assert!(contacts.into_iter().flatten().any(|value| value.0 == 0.5));
    }
}
