//! 缝合阶段的局部顶点误差证书匹配。

use rcmg_core::XYZ;
use rcmg_topo::{BRepEdge, BRepTopology, VertexId, evaluate_curve};

use crate::exact_numeric_tolerance::accumulated_tolerance_budget;

/// 一个可由局部误差证书覆盖的既有顶点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CompatibleVertex {
    pub(super) id: VertexId,
    pub(super) residual: f32,
}

/// 查找最近的可焊接顶点，而不是依赖插入顺序选择首个候选。
///
/// 顶点自身公差记录前序投影、切分和焊接累计的局部误差。这里把该证书与
/// 本次操作公差组合，只放宽关联顶点，不改变整个缝合任务的几何容差。
pub(super) fn nearest_compatible_vertex(
    topology: &BRepTopology,
    point: XYZ<f32>,
    source_tolerance: f32,
    operation_tolerance: f32,
) -> Option<CompatibleVertex> {
    topology
        .vertices
        .iter()
        .filter_map(|candidate| {
            let residual = (candidate.point - point).length();
            let budget = accumulated_tolerance_budget(
                candidate.tolerance.max(source_tolerance),
                operation_tolerance,
                candidate.point,
                point,
            )?;
            (residual <= budget).then_some(CompatibleVertex {
                id: candidate.id,
                residual,
            })
        })
        .min_by(|left, right| left.residual.total_cmp(&right.residual))
}

/// 判断一条端点跨度是否已完全落入两个端点的局部误差证书。
///
/// 这种边没有可解析的有限几何长度，必须保持为退化拓扑边；否则两个端点独立
/// 焊接到不同代表点后，零边会被错误扩张并复用邻接的普通微边。
pub(super) fn certified_degenerate_span(
    first_point: XYZ<f32>,
    first_tolerance: f32,
    second_point: XYZ<f32>,
    second_tolerance: f32,
    operation_tolerance: f32,
) -> bool {
    let residual = (second_point - first_point).length();
    accumulated_tolerance_budget(
        first_tolerance.max(second_tolerance),
        operation_tolerance,
        first_point,
        second_point,
    )
    .is_some_and(|budget| residual <= budget)
}

/// 判断有限曲线的全部代表性跨度是否落入端点局部误差证书。
///
/// 闭合周期边的拓扑起终点天然相同，但曲线内部具有非零跨度，不能仅凭端点
/// 距离把整圆或其他闭合曲线误判成退化边。
pub(super) fn certified_degenerate_edge(
    edge: &BRepEdge,
    first_point: XYZ<f32>,
    first_tolerance: f32,
    second_point: XYZ<f32>,
    second_tolerance: f32,
    operation_tolerance: f32,
) -> bool {
    if !certified_degenerate_span(
        first_point,
        first_tolerance,
        second_point,
        second_tolerance,
        operation_tolerance,
    ) {
        return false;
    }
    [0.25_f32, 0.5, 0.75].into_iter().all(|fraction| {
        let parameter = edge.parameter_range.0
            + (edge.parameter_range.1 - edge.parameter_range.0) * fraction;
        let point = evaluate_curve(&edge.curve, parameter);
        let residual = (point - first_point).length();
        accumulated_tolerance_budget(
            first_tolerance.max(second_tolerance),
            operation_tolerance,
            first_point,
            point,
        )
        .is_some_and(|budget| residual <= budget)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::TAU;
    use rcmg_topo::CurveGeometry;

    #[test]
    fn local_certificate_welds_accumulated_projection_gap() {
        let mut topology = BRepTopology::new();
        let vertex = topology.add_vertex(XYZ::new(43.104_576, -1.327_081_2, 0.0));
        topology.vertices[vertex.0].tolerance = 3.0e-5;

        let found = nearest_compatible_vertex(
            &topology,
            XYZ::new(43.104_576, -1.327_060_7, 0.0),
            1.0e-5,
            1.0e-5,
        )
        .expect("局部误差证书应覆盖累计投影微间隙");

        assert_eq!(found.id, vertex);
        assert!(found.residual > 1.0e-5);
    }

    #[test]
    fn unrelated_vertex_is_not_welded_by_local_certificate() {
        let mut topology = BRepTopology::new();
        let vertex = topology.add_vertex(XYZ::new(1.0, 2.0, 3.0));
        topology.vertices[vertex.0].tolerance = 2.0e-5;

        assert!(
            nearest_compatible_vertex(
                &topology,
                XYZ::new(1.001, 2.0, 3.0),
                2.0e-5,
                1.0e-5,
            )
            .is_none()
        );
    }

    #[test]
    fn numerical_zero_span_is_not_promoted_to_an_adjacent_micro_edge() {
        assert!(certified_degenerate_span(
            XYZ::new(8.671_794, -9.852_188, 12.0),
            1.0e-5,
            XYZ::new(8.671_794, -9.852_188, 12.0),
            1.0e-5,
            1.0e-5,
        ));
        assert!(!certified_degenerate_span(
            XYZ::new(8.671_794, -9.852_188, 12.0),
            1.0e-6,
            XYZ::new(8.670_794, -9.852_188, 12.0),
            1.0e-6,
            1.0e-5,
        ));
    }

    #[test]
    fn closed_periodic_circle_is_not_a_degenerate_edge() {
        let mut topology = BRepTopology::new();
        let point = XYZ::new(4.0, 0.0, 0.0);
        let vertex = topology.add_vertex(point);
        let edge = topology.add_edge(
            vertex,
            vertex,
            CurveGeometry::CircularArc {
                center: XYZ::ZERO,
                normal: XYZ::new(0.0, 0.0, 1.0),
                reference_direction: XYZ::new(1.0, 0.0, 0.0),
                radius: 4.0,
                start_angle: 0.0,
                end_angle: TAU,
            },
            (0.0, TAU),
        );

        assert!(!certified_degenerate_edge(
            &topology.edges[edge.0],
            point,
            1.0e-6,
            point,
            1.0e-6,
            1.0e-6,
        ));
    }
}
