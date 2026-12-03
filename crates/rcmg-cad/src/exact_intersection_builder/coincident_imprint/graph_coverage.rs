//! 重合边界在交图中的覆盖、续接链与未覆盖参数区间判定。

use super::*;

fn graph_contains_segment(
    graph: &crate::ExactIntersectionGraph,
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    target_face: FaceId,
    tool_face: FaceId,
    tolerance: f32,
) -> bool {
    let start = curve.evaluate(range.0);
    let middle = curve.evaluate((range.0 + range.1) * 0.5);
    let end = curve.evaluate(range.1);
    let target_ref = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: target_face,
    };
    let tool_ref = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: tool_face,
    };
    let exact_match = graph.edges.iter().filter(|candidate| {
        candidate.first_face == target_ref
            || candidate.second_face == target_ref
            || candidate.first_face == tool_ref
            || candidate.second_face == tool_ref
    }).any(|candidate| {
        let candidate_start = candidate.curve.evaluate(candidate.parameter_range.0);
        let candidate_middle = candidate
            .curve
            .evaluate((candidate.parameter_range.0 + candidate.parameter_range.1) * 0.5);
        let candidate_end = candidate.curve.evaluate(candidate.parameter_range.1);
        ((candidate_start - start).length() <= tolerance
            && (candidate_middle - middle).length() <= tolerance
            && (candidate_end - end).length() <= tolerance)
            || ((candidate_start - end).length() <= tolerance
                && (candidate_middle - middle).length() <= tolerance
                && (candidate_end - start).length() <= tolerance)
    });
    exact_match
        || (matches!(curve, ExactIntersectionCurve3::Line(_))
            && graph_line_chain_covers(
                graph,
                start,
                end,
                target_ref,
                tool_ref,
                tolerance,
            ))
        || graph_circle_segment_is_covered(
            graph,
            curve,
            range,
            target_ref,
            tool_ref,
            tolerance,
        )
}

/// 查找与新压印段几何连续且端点相接的唯一既有 strand。
pub(super) fn continuation_strand(
    graph: &crate::ExactIntersectionGraph,
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    target_face: FaceId,
    tool_face: FaceId,
    tolerance: f32,
) -> Option<crate::IntersectionStrandId> {
    let target_ref = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: target_face,
    };
    let tool_ref = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: tool_face,
    };
    let endpoints = [curve.evaluate(range.0), curve.evaluate(range.1)];
    let mut strands = Vec::new();
    for candidate in &graph.edges {
        if candidate.first_face != target_ref
            && candidate.second_face != target_ref
            && candidate.first_face != tool_ref
            && candidate.second_face != tool_ref
        {
            continue;
        }
        let candidate_endpoints = [
            candidate.curve.evaluate(candidate.parameter_range.0),
            candidate.curve.evaluate(candidate.parameter_range.1),
        ];
        if !endpoints.iter().any(|endpoint| {
            candidate_endpoints
                .iter()
                .any(|candidate| (*endpoint - *candidate).length() <= tolerance)
        }) || !intersection_curves_share_support(curve, &candidate.curve, tolerance)
        {
            continue;
        }
        if !strands.contains(&candidate.strand_id) {
            strands.push(candidate.strand_id);
        }
    }
    if strands.len() == 1 {
        Some(strands[0])
    } else {
        None
    }
}

fn intersection_curves_share_support(
    first: &ExactIntersectionCurve3,
    second: &ExactIntersectionCurve3,
    tolerance: f32,
) -> bool {
    match (first, second) {
        (ExactIntersectionCurve3::Circle(first), ExactIntersectionCurve3::Circle(second)) => {
            circles_share_support(first, second, tolerance)
        }
        (ExactIntersectionCurve3::Line(_), ExactIntersectionCurve3::Line(_)) => {
            let first_start = first.evaluate(0.0);
            let first_end = first.evaluate(1.0);
            let second_start = second.evaluate(0.0);
            let second_end = second.evaluate(1.0);
            let direction = first_end - first_start;
            let second_direction = second_end - second_start;
            let length = direction.length();
            let second_length = second_direction.length();
            length > tolerance
                && second_length > tolerance
                && direction
                    .normalize()
                    .cross(second_direction.normalize())
                    .length()
                    <= tolerance
                && (second_start - first_start).cross(direction).length()
                    <= tolerance * length
        }
        _ => false,
    }
}

/// 从待压印参数区间中扣除已有的同圆交线覆盖。
pub(super) fn graph_uncovered_ranges(
    graph: &crate::ExactIntersectionGraph,
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    target_face: FaceId,
    tool_face: FaceId,
    tolerance: f32,
) -> Vec<(f32, f32)> {
    if graph_contains_segment(graph, curve, range, target_face, tool_face, tolerance) {
        return Vec::new();
    }
    let ExactIntersectionCurve3::Circle(source) = curve else {
        return alloc::vec![range];
    };
    if source.radius <= tolerance || source.normal.length() <= tolerance {
        return alloc::vec![range];
    }
    let target_ref = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: target_face,
    };
    let tool_ref = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: tool_face,
    };
    let source_axis = source.normal.normalize();
    let source_start = curve.evaluate(range.0) - source.center;
    let mut covered = Vec::new();
    for candidate in &graph.edges {
        if candidate.first_face != target_ref
            && candidate.second_face != target_ref
            && candidate.first_face != tool_ref
            && candidate.second_face != tool_ref
        {
            continue;
        }
        let ExactIntersectionCurve3::Circle(candidate_circle) = &candidate.curve else {
            continue;
        };
        if !circles_share_support(source, candidate_circle, tolerance) {
            continue;
        }
        let candidate_start =
            candidate.curve.evaluate(candidate.parameter_range.0) - source.center;
        let offset = source_axis
            .dot(source_start.cross(candidate_start))
            .atan2(source_start.dot(candidate_start));
        let orientation = if source_axis.dot(candidate_circle.normal.normalize()) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let sweep = (candidate.parameter_range.1 - candidate.parameter_range.0) * orientation;
        for turn in -2_i32..=2 {
            let start = range.0 + offset + turn as f32 * core::f32::consts::TAU;
            covered.push((start.min(start + sweep), start.max(start + sweep)));
        }
    }
    subtract_parameter_coverage(range, covered, tolerance / source.radius)
}

fn subtract_parameter_coverage(
    range: (f32, f32),
    mut covered: Vec<(f32, f32)>,
    parameter_tolerance: f32,
) -> Vec<(f32, f32)> {
    let start = range.0.min(range.1);
    let end = range.0.max(range.1);
    covered.sort_by(|first, second| first.0.total_cmp(&second.0));
    let mut result = Vec::new();
    let mut cursor = start;
    for (covered_start, covered_end) in covered {
        if covered_end <= cursor + parameter_tolerance || covered_start >= end {
            continue;
        }
        if covered_start > cursor + parameter_tolerance {
            result.push((cursor, covered_start.min(end)));
        }
        cursor = cursor.max(covered_end);
        if cursor >= end - parameter_tolerance {
            break;
        }
    }
    if cursor < end - parameter_tolerance {
        result.push((cursor, end));
    }
    if range.0 <= range.1 {
        result
    } else {
        result
            .into_iter()
            .rev()
            .map(|(first, second)| (second, first))
            .collect()
    }
}

/// 判断与当前面相关的既有交线区间是否连续覆盖待压印直线。
fn graph_line_chain_covers(
    graph: &crate::ExactIntersectionGraph,
    start: XYZ<f32>,
    end: XYZ<f32>,
    target_ref: IntersectionFaceRef,
    tool_ref: IntersectionFaceRef,
    tolerance: f32,
) -> bool {
    let direction = end - start;
    let length_squared = direction.dot(direction);
    if length_squared <= f32::MIN_POSITIVE {
        return false;
    }
    let parameter_tolerance = tolerance / length_squared.sqrt();
    let mut intervals = graph
        .edges
        .iter()
        .filter(|candidate| {
            candidate.first_face == target_ref
                || candidate.second_face == target_ref
                || candidate.first_face == tool_ref
                || candidate.second_face == tool_ref
        })
        .filter_map(|candidate| {
            let candidate_start = candidate.curve.evaluate(candidate.parameter_range.0);
            let candidate_end = candidate.curve.evaluate(candidate.parameter_range.1);
            let all_on_line = [0.0_f32, 0.25, 0.5, 0.75, 1.0]
                .into_iter()
                .all(|fraction| {
                    let parameter = candidate.parameter_range.0
                        + (candidate.parameter_range.1 - candidate.parameter_range.0) * fraction;
                    let point = candidate.curve.evaluate(parameter);
                    (point - start).cross(direction).length()
                        <= tolerance * length_squared.sqrt()
                });
            if !all_on_line {
                return None;
            }
            let first = (candidate_start - start).dot(direction) / length_squared;
            let second = (candidate_end - start).dot(direction) / length_squared;
            let interval = (first.min(second), first.max(second));
            (interval.1 >= -parameter_tolerance
                && interval.0 <= 1.0 + parameter_tolerance)
                .then_some(interval)
        })
        .collect::<Vec<_>>();
    intervals.sort_by(|first, second| first.0.total_cmp(&second.0));
    let mut covered_until = 0.0_f32;
    for (interval_start, interval_end) in intervals {
        if interval_start > covered_until + parameter_tolerance {
            return false;
        }
        covered_until = covered_until.max(interval_end);
        if covered_until >= 1.0 - parameter_tolerance {
            return true;
        }
    }
    false
}

/// 判断已有同圆交线是否完整包含待压印圆弧。
fn graph_circle_segment_is_covered(
    graph: &crate::ExactIntersectionGraph,
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    target_ref: IntersectionFaceRef,
    tool_ref: IntersectionFaceRef,
    tolerance: f32,
) -> bool {
    let ExactIntersectionCurve3::Circle(source) = curve else {
        return false;
    };
    let source_points = [0.0_f32, 0.25, 0.5, 0.75, 1.0].map(|fraction| {
        curve.evaluate(range.0 + (range.1 - range.0) * fraction)
    });
    graph.edges.iter().any(|candidate| {
        if candidate.first_face != target_ref
            && candidate.second_face != target_ref
            && candidate.first_face != tool_ref
            && candidate.second_face != tool_ref
        {
            return false;
        }
        let ExactIntersectionCurve3::Circle(candidate_circle) = &candidate.curve else {
            return false;
        };
        let candidate_start = candidate.curve.evaluate(candidate.parameter_range.0);
        circles_share_support(source, candidate_circle, tolerance)
            && source_points.into_iter().all(|point| {
                point_is_on_circle_interval(
                    candidate_circle,
                    candidate.parameter_range,
                    candidate_start,
                    point,
                    tolerance,
                )
            })
    })
}

fn circles_share_support(
    first: &ExactCircle3,
    second: &ExactCircle3,
    tolerance: f32,
) -> bool {
    (first.center - second.center).length() <= tolerance
        && (first.radius - second.radius).abs() <= tolerance
        && first.normal.length() > tolerance
        && second.normal.length() > tolerance
        && first
            .normal
            .normalize()
            .cross(second.normal.normalize())
            .length()
            <= tolerance
}

fn point_is_on_circle_interval(
    circle: &ExactCircle3,
    range: (f32, f32),
    interval_start: XYZ<f32>,
    point: XYZ<f32>,
    tolerance: f32,
) -> bool {
    if circle.radius <= tolerance || circle.normal.length() <= tolerance {
        return false;
    }
    let axis = circle.normal.normalize();
    let start = interval_start - circle.center;
    let radial = point - circle.center;
    if (radial.length() - circle.radius).abs() > tolerance
        || axis.dot(radial).abs() > tolerance
    {
        return false;
    }
    let sweep = range.1 - range.0;
    let angular_tolerance = tolerance / circle.radius;
    if sweep.abs() >= core::f32::consts::TAU - angular_tolerance {
        return true;
    }
    let mut angle = axis
        .dot(start.cross(radial))
        .atan2(start.dot(radial));
    if sweep >= 0.0 {
        while angle < -angular_tolerance {
            angle += core::f32::consts::TAU;
        }
        angle <= sweep + angular_tolerance
    } else {
        while angle > angular_tolerance {
            angle -= core::f32::consts::TAU;
        }
        angle >= sweep - angular_tolerance
    }
}
