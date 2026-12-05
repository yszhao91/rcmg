//! 图节点的原生几何关系、周期闭合与既有段匹配；数据/事务留在父模块。
use super::*;

/// 原节点累计预算政策；完整源容差迁移单列，不能只改图准入而漏掉谱系/端点消费者。
pub(super) fn same_graph_point(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    crate::exact_numeric_tolerance::accumulated_tolerance_budget(0.0, tolerance, first, second)
        .is_some_and(|budget| (first - second).length() <= budget)
}

pub(crate) fn periodic_closed(
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    _tolerance: f32,
) -> bool {
    match curve {
        ExactIntersectionCurve3::Circle(_) | ExactIntersectionCurve3::Ellipse(_) => {
            let span = (parameter_range.1 - parameter_range.0).abs();
            let turns = (span / core::f32::consts::TAU).round();
            turns >= 1.0
                && crate::exact_numeric_tolerance::same_parameter_ulp(
                    span,
                    turns * core::f32::consts::TAU,
                    4,
                )
        }
        ExactIntersectionCurve3::Spline(spline) => {
            let native = spline.parameter_range();
            spline.is_closed()
                && crate::exact_numeric_tolerance::same_parameter_ulp(
                    parameter_range.0,
                    native.0,
                    4,
                )
                && crate::exact_numeric_tolerance::same_parameter_ulp(
                    parameter_range.1,
                    native.1,
                    4,
                )
        }
        ExactIntersectionCurve3::Line(_) => false,
    }
}

pub(super) fn graph_curve_point(curve: &ExactIntersectionCurve3, parameter: f32) -> XYZ<f32> {
    match curve {
        ExactIntersectionCurve3::Circle(_) | ExactIntersectionCurve3::Ellipse(_) => {
            curve.evaluate(parameter.rem_euclid(core::f32::consts::TAU))
        }
        ExactIntersectionCurve3::Line(_) | ExactIntersectionCurve3::Spline(_) => {
            curve.evaluate(parameter)
        }
    }
}

pub(super) fn equivalent_segment(
    edge: &ExactIntersectionEdge,
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    nodes: [IntersectionNodeId; 2],
    faces: [IntersectionFaceRef; 2],
    tolerance: f32,
) -> bool {
    let same_faces = (edge.first_face == faces[0] && edge.second_face == faces[1])
        || (edge.first_face == faces[1] && edge.second_face == faces[0]);
    if !same_faces {
        return false;
    }
    let direct = edge.start == nodes[0] && edge.end == nodes[1];
    let reversed = edge.start == nodes[1] && edge.end == nodes[0];
    (direct && sampled_segment_match(edge, curve, parameter_range, false, tolerance))
        || (reversed && sampled_segment_match(edge, curve, parameter_range, true, tolerance))
}

fn sampled_segment_match(
    edge: &ExactIntersectionEdge,
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    reversed: bool,
    tolerance: f32,
) -> bool {
    [0.0_f32, 0.25, 0.5, 0.75, 1.0].into_iter().all(|fraction| {
        let candidate_parameter =
            parameter_range.0 + (parameter_range.1 - parameter_range.0) * fraction;
        let existing_fraction = if reversed { 1.0 - fraction } else { fraction };
        let existing_parameter = edge.parameter_range.0
            + (edge.parameter_range.1 - edge.parameter_range.0) * existing_fraction;
        (graph_curve_point(curve, candidate_parameter)
            - graph_curve_point(&edge.curve, existing_parameter))
        .length()
            <= tolerance
    })
}
