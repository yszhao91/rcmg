//! 原有限曲线方向/参数域匹配判据，供同一缝合点边复制使用。
use rcmg_topo::evaluate_curve;

pub(super) fn equivalent_edge(
    a: &rcmg_topo::BRepEdge,
    b: &rcmg_topo::BRepEdge,
    same_direction: bool,
    inherited_tolerance: f32,
    operation_tolerance: f32,
) -> bool {
    // 缝合比较的是有限几何边，而不是支撑曲线的参数命名。
    // 相同圆弧/直线在两个面上允许具有不同参数域及相反参数方向。
    [0.0_f32, 0.25, 0.5, 0.75, 1.0].into_iter().all(|fraction| {
        let a_parameter =
            a.parameter_range.0 + (a.parameter_range.1 - a.parameter_range.0) * fraction;
        let b_fraction = if same_direction {
            fraction
        } else {
            1.0 - fraction
        };
        let b_parameter =
            b.parameter_range.0 + (b.parameter_range.1 - b.parameter_range.0) * b_fraction;
        let a_point = evaluate_curve(&a.curve, a_parameter);
        let b_point = evaluate_curve(&b.curve, b_parameter);
        let residual = (a_point - b_point).length();
        crate::exact_numeric_tolerance::accumulated_tolerance_budget(
            inherited_tolerance,
            operation_tolerance,
            a_point,
            b_point,
        )
        .is_some_and(|budget| residual <= budget)
    })
}

pub(super) fn matching_direction(
    source: &rcmg_topo::BRepEdge,
    target: &rcmg_topo::BRepEdge,
    endpoint_direction: bool,
    inherited_tolerance: f32,
    operation_tolerance: f32,
) -> Option<bool> {
    [endpoint_direction, !endpoint_direction]
        .into_iter()
        .find(|same_direction| {
            equivalent_edge(
                source,
                target,
                *same_direction,
                inherited_tolerance,
                operation_tolerance,
            )
        })
}
