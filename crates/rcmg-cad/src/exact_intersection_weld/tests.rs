use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, FaceId};

use crate::{
    ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine,
    ExcludedOperandIntersectionEdge, IntersectionFaceRef, IntersectionOperand,
    MaterializedIntersectionEdge, OperandIntersectionExclusionReason, append_brep,
};

use super::weld_materialized_intersections;

#[test]
fn weld_uses_each_sides_brep_subrange_and_independent_orientation() {
    let target_face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    };
    let tool_face = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(0),
    };
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let graph_edge_id = graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: XYZ::ZERO,
                direction: XYZ::new(10.0, 0.0, 0.0),
            }),
            (0.25, 0.5),
            target_face,
            tool_face,
            String::from("诊断名称不得参与焊接"),
        )
        .expect("图子边应有效");
    let graph_edge = &graph.edges[graph_edge_id.0];

    let mut target = BRepTopology::new();
    let target_start = target.add_vertex(XYZ::new(2.5, 0.0, 0.0));
    let target_end = target.add_vertex(XYZ::new(5.0, 0.0, 0.0));
    let target_edge = target.add_edge(
        target_start,
        target_end,
        CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(10.0, 0.0, 0.0),
        },
        (0.25, 0.5),
    );
    let target_mapping = MaterializedIntersectionEdge::new(
        graph_edge,
        graph_edge.parameter_range,
        target_edge,
        (0.25, 0.5),
        false,
        target_face,
        FaceId(0),
    );

    let mut tool = BRepTopology::new();
    let tool_start = tool.add_vertex(XYZ::new(5.0, 0.0, 0.0));
    let tool_end = tool.add_vertex(XYZ::new(2.5, 0.0, 0.0));
    let tool_edge = tool.add_edge(
        tool_start,
        tool_end,
        CurveGeometry::Line {
            start: XYZ::new(5.0, 0.0, 0.0),
            end: XYZ::new(2.5, 0.0, 0.0),
        },
        (0.0, 1.0),
    );
    let tool_mapping = MaterializedIntersectionEdge::new(
        graph_edge,
        graph_edge.parameter_range,
        tool_edge,
        (0.0, 1.0),
        true,
        tool_face,
        FaceId(0),
    );

    let mut combined = BRepTopology::new();
    let target_append = append_brep(&mut combined, &target);
    let tool_append = append_brep(&mut combined, &tool);
    let welded = weld_materialized_intersections(
        &mut combined,
        &graph,
        &target_append,
        &tool_append,
        &[target_mapping],
        &[tool_mapping],
        1.0e-6,
    )
    .expect("不同 B-Rep 参数区间应通过同一 graph 子区间焊接");

    assert_eq!(welded.len(), 1);
    assert_eq!(welded[0].graph_edge, graph_edge_id);
    combined.validate().expect("焊接后拓扑应有效");
}

#[test]
fn weld_skips_only_edges_with_explicit_operand_domain_exclusions() {
    let target_face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    };
    let tool_face = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(0),
    };
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let graph_edge = graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: XYZ::ZERO,
                direction: XYZ::new(1.0, 0.0, 0.0),
            }),
            (0.0, 1.0),
            target_face,
            tool_face,
            String::from("操作数域外排除测试"),
        )
        .expect("测试图边应有效");
    let target_exclusion = ExcludedOperandIntersectionEdge {
        graph_edge,
        source_face: target_face,
        reason: OperandIntersectionExclusionReason::OutsideLeafDomains,
    };
    let tool_exclusion = ExcludedOperandIntersectionEdge {
        graph_edge,
        source_face: tool_face,
        reason: OperandIntersectionExclusionReason::OutsideLeafDomains,
    };
    let mut combined = BRepTopology::new();
    let target_append = append_brep(&mut combined, &BRepTopology::new());
    let tool_append = append_brep(&mut combined, &BRepTopology::new());
    let welded = super::weld_materialized_intersections_with_exclusions(
        &mut combined,
        &graph,
        &target_append,
        &tool_append,
        &[],
        &[],
        &[target_exclusion],
        &[tool_exclusion],
        1.0e-6,
    )
    .expect("双侧显式域外证据应允许跳过公共焊接");
    assert!(welded.is_empty());

    let wrong_target_exclusion = ExcludedOperandIntersectionEdge {
        source_face: tool_face,
        ..target_exclusion
    };
    assert!(matches!(
        super::weld_materialized_intersections_with_exclusions(
            &mut combined,
            &graph,
            &target_append,
            &tool_append,
            &[],
            &[],
            &[wrong_target_exclusion],
            &[tool_exclusion],
            1.0e-5,
        ),
        Err(super::ExactIntersectionWeldError::MissingOrDuplicateMapping(id)) if id == graph_edge
    ));

    assert!(matches!(
        super::weld_materialized_intersections_with_exclusions(
            &mut combined,
            &graph,
            &target_append,
            &tool_append,
            &[],
            &[],
            &[target_exclusion],
            &[],
            1.0e-6,
        ),
        Err(super::ExactIntersectionWeldError::MissingOrDuplicateMapping(value))
            if value == graph_edge
    ));
}

#[test]
fn co_located_target_vertex_aliases_share_one_tool_replacement() {
    let mut topology = BRepTopology::new();
    let canonical = topology.add_vertex(XYZ::new(1.0, 2.0, 3.0));
    let alias = topology.add_vertex(XYZ::new(1.0 + 2.0e-4, 2.0, 3.0));
    topology.vertices[canonical.0].tolerance = 6.4e-4;
    topology.vertices[alias.0].tolerance = 6.4e-4;
    let tool = topology.add_vertex(XYZ::ZERO);
    let far = topology.add_vertex(XYZ::new(2.0, 2.0, 3.0));
    let alias_edge = topology.add_edge(
        canonical,
        alias,
        CurveGeometry::Line {
            start: topology.vertices[canonical.0].point,
            end: topology.vertices[alias.0].point,
        },
        (0.0, 1.0),
    );
    let mut replacements = Vec::new();

    super::add_vertex_replacement(&mut replacements, &topology, tool, alias, 1.0e-6)
        .expect("容差内的目标顶点别名应允许共享工具顶点");
    super::add_vertex_replacement(&mut replacements, &topology, tool, canonical, 1.0e-6)
        .expect("几何重合别名应归一到稳定目标");
    assert!(replacements.contains(&(tool, canonical)));
    assert!(replacements.contains(&(alias, canonical)));

    assert!(matches!(
        super::add_vertex_replacement(&mut replacements, &topology, tool, far, 1.0e-6),
        Err(super::ExactIntersectionWeldError::ConflictingVertexMap(id)) if id == tool
    ));

    super::apply_vertex_replacements(&mut topology, &replacements, 1.0e-6)
        .expect("同一图节点证明的目标别名应安全坍缩");
    assert_eq!(topology.edges[alias_edge.0].start_vertex, canonical);
    assert_eq!(topology.edges[alias_edge.0].end_vertex, canonical);
    assert!(topology.edges[alias_edge.0].degenerate);
}
