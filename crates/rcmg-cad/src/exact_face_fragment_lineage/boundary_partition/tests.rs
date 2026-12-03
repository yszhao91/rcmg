use alloc::string::String;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, SurfaceGeometry};

use crate::{
    ExactAnalyticSurface, ExactCircle3, ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine,
    FaceFragmentLineage, IntersectionFaceRef, IntersectionMaterializeOptions, IntersectionOperand,
    build_face_intersection_chain, materialize_closed_face_chain_on_face_auto,
    materialize_open_face_chain_on_face_auto,
};
use crate::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};

fn plate() -> (BRepTopology, FaceId, ExactAnalyticSurface) {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::ZERO,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("测试标架应有效");
    let topology = ExactPrimitiveFactory::cuboid(
        frame,
        [10.0, 10.0, 1.0],
        ExactPrimitiveOptions::default(),
    )
    .expect("测试板应构造成功");
    let face_id = topology
        .faces
        .iter()
        .find(|face| match face.surface {
            SurfaceGeometry::Plane(plane) => {
                (plane.origin.z - 1.0).abs() <= 1.0e-6
                    && plane.u_axis.cross(plane.v_axis).normalize().z.abs() > 0.9
            }
            _ => false,
        })
        .map(|face| face.id)
        .expect("测试板应包含顶面");
    let surface = ExactAnalyticSurface::from_geometry(&topology.faces[face_id.0].surface)
        .expect("顶面应为解析平面");
    (topology, face_id, surface)
}

fn target_face(face_id: FaceId) -> IntersectionFaceRef {
    IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id,
    }
}

fn tool_face(index: usize) -> IntersectionFaceRef {
    IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(index),
    }
}

fn add_line(
    graph: &mut ExactIntersectionGraph,
    face_id: FaceId,
    start: XYZ<f32>,
    end: XYZ<f32>,
    tool_index: usize,
) -> crate::IntersectionEdgeId {
    graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: start,
                direction: end - start,
            }),
            (0.0, 1.0),
            target_face(face_id),
            tool_face(tool_index),
            String::from("仅用于诊断且不得参与谱系判断"),
        )
        .expect("测试直线应加入交线图")
}

fn descendants_after_split(face_id: FaceId, previous_count: usize, current_count: usize) -> Vec<FaceId> {
    let mut result = alloc::vec![face_id];
    result.extend((previous_count..current_count).map(FaceId));
    result
}

fn assert_parent_contract(
    source: &ExactIntersectionGraph,
    refined: &ExactIntersectionGraph,
    source_edge: crate::IntersectionEdgeId,
    expected_children: usize,
) {
    let authority = &source.edges[source_edge.0];
    let children = refined
        .edges
        .iter()
        .filter(|edge| edge.parent_edge == authority.parent_edge)
        .collect::<Vec<_>>();
    assert_eq!(children.len(), expected_children);
    for child in children {
        assert_eq!(child.strand_id, authority.strand_id);
        assert_eq!(child.parent_edge, authority.parent_edge);
        assert_eq!(child.first_face, authority.first_face);
        assert_eq!(child.second_face, authority.second_face);
    }
}

fn incident_edges(graph: &ExactIntersectionGraph, point: XYZ<f32>) -> usize {
    let node = graph
        .nodes
        .iter()
        .find(|node| node.point.distance(point) <= graph.tolerance)
        .expect("交点应物化为共享图节点");
    graph
        .edges
        .iter()
        .filter(|edge| edge.start == node.id || edge.end == node.id)
        .count()
}

#[test]
fn crossing_open_strands_split_both_parents_at_one_shared_node() {
    let (mut topology, face_id, surface) = plate();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let vertical = add_line(
        &mut graph,
        face_id,
        XYZ::new(5.0, 0.0, 1.0),
        XYZ::new(5.0, 10.0, 1.0),
        face_id.0,
    );
    let horizontal = add_line(
        &mut graph,
        face_id,
        XYZ::new(0.0, 5.0, 1.0),
        XYZ::new(10.0, 5.0, 1.0),
        face_id.0,
    );
    let vertical_chain = build_face_intersection_chain(&graph, target_face(face_id), &[vertical])
        .expect("首条开放链应有效");
    let horizontal_chain =
        build_face_intersection_chain(&graph, target_face(face_id), &[horizontal])
            .expect("次条开放链应有效");
    let previous_face_count = topology.faces.len();
    let first_split = materialize_open_face_chain_on_face_auto(
        &mut topology,
        &graph,
        &vertical_chain,
        face_id,
        surface,
        IntersectionMaterializeOptions::default(),
    )
    .expect("首条开放链应完成面分裂");
    let mut lineage = FaceFragmentLineage::new(target_face(face_id));
    lineage
        .replace_descendant(
            face_id,
            &descendants_after_split(face_id, previous_face_count, topology.faces.len()),
        )
        .expect("面谱系应更新为当前叶子");

    let refined = lineage
        .refine_graph_for_chain(
            &topology,
            &graph,
            &horizontal_chain,
            surface,
            &first_split.edges,
            IntersectionMaterializeOptions::default(),
        )
        .expect("参数域边界交点应切分双方权威图边");

    refined.validate().expect("细分图应保持有效");
    assert_parent_contract(&graph, &refined, vertical, 2);
    assert_parent_contract(&graph, &refined, horizontal, 2);
    assert_eq!(incident_edges(&refined, XYZ::new(5.0, 5.0, 1.0)), 4);
}

#[test]
fn crossing_a_closed_strand_preserves_loop_parent_and_two_shared_nodes() {
    let (mut topology, face_id, surface) = plate();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let circle = graph
        .add_segment(
            ExactIntersectionCurve3::Circle(ExactCircle3 {
                center: XYZ::new(5.0, 5.0, 1.0),
                normal: XYZ::new(0.0, 0.0, 1.0),
                radius: 2.0,
            }),
            (0.0, core::f32::consts::TAU),
            target_face(face_id),
            tool_face(0),
            String::from("闭环诊断名称"),
        )
        .expect("测试圆应加入交线图");
    let crossing = add_line(
        &mut graph,
        face_id,
        XYZ::new(0.0, 5.0, 1.0),
        XYZ::new(10.0, 5.0, 1.0),
        1,
    );
    let circle_chain = build_face_intersection_chain(&graph, target_face(face_id), &[circle])
        .expect("圆应形成闭环链");
    let crossing_chain = build_face_intersection_chain(&graph, target_face(face_id), &[crossing])
        .expect("穿越线应形成开放链");
    let previous_face_count = topology.faces.len();
    let first_split = materialize_closed_face_chain_on_face_auto(
        &mut topology,
        &graph,
        &circle_chain,
        face_id,
        surface,
        IntersectionMaterializeOptions::default(),
    )
    .expect("闭环应完成面分裂");
    let mut lineage = FaceFragmentLineage::new(target_face(face_id));
    lineage
        .replace_descendant(
            face_id,
            &descendants_after_split(face_id, previous_face_count, topology.faces.len()),
        )
        .expect("闭环分裂后的面谱系应有效");

    let refined = lineage
        .refine_graph_for_chain(
            &topology,
            &graph,
            &crossing_chain,
            surface,
            &first_split.edges,
            IntersectionMaterializeOptions::default(),
        )
        .expect("穿越闭环应直接求得两个参数域交点");

    refined.validate().expect("闭环细分图应保持有效");
    assert_parent_contract(&graph, &refined, circle, 2);
    assert_parent_contract(&graph, &refined, crossing, 3);
    assert_eq!(incident_edges(&refined, XYZ::new(3.0, 5.0, 1.0)), 4);
    assert_eq!(incident_edges(&refined, XYZ::new(7.0, 5.0, 1.0)), 4);
}

#[test]
fn shared_operand_replay_routes_already_split_strand_segments_to_leaf_faces() {
    let (topology, face_id, _) = plate();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let vertical = add_line(
        &mut graph,
        face_id,
        XYZ::new(5.0, 0.0, 1.0),
        XYZ::new(5.0, 10.0, 1.0),
        face_id.0,
    );
    let horizontal = add_line(
        &mut graph,
        face_id,
        XYZ::new(0.0, 5.0, 1.0),
        XYZ::new(10.0, 5.0, 1.0),
        face_id.0,
    );

    let refined = crate::exact_shared_intersection_refinement::refine_shared_intersection_graph(
        &topology,
        &topology,
        &graph,
        IntersectionMaterializeOptions::default(),
    )
    .expect("两操作数应共同收敛到同一份细分图");

    refined.validate().expect("共享细分图应有效");
    assert_parent_contract(&graph, &refined, vertical, 2);
    assert_parent_contract(&graph, &refined, horizontal, 2);
    assert_eq!(incident_edges(&refined, XYZ::new(5.0, 5.0, 1.0)), 4);
}
