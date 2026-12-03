use alloc::string::String;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId};

use super::{refine_materialized_owners, refine_stale_mappings};
use crate::{
    CertifiedBoundaryReuse, ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine,
    IntersectionFaceRef, IntersectionOperand, MaterializedIntersectionEdge,
};

#[test]
fn adjacent_face_partial_reuse_refines_the_previous_owner_graph_edge() {
    let owner_face = face(IntersectionOperand::Target, 2);
    let adjacent_face = face(IntersectionOperand::Target, 3);
    let tool_face = face(IntersectionOperand::Tool(0), 4);
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let owner = add_line(&mut graph, owner_face, tool_face, 0.0, "既有边");
    let reused = add_line(&mut graph, adjacent_face, tool_face, 1.0, "相邻面复用边");
    let materialized = MaterializedIntersectionEdge::new(
        &graph.edges[owner.0],
        (0.0, 10.0),
        EdgeId(7),
        (20.0, 30.0),
        false,
        owner_face,
        FaceId(9),
    );
    let reuse = CertifiedBoundaryReuse::new(
        &graph.edges[reused.0],
        (0.0, 10.0),
        EdgeId(7),
        (22.0, 26.0),
        false,
        adjacent_face,
        FaceId(10),
    );

    let refined = refine_materialized_owners(&graph, &[reuse], &[materialized])
        .expect("相邻面切分应可反映射")
        .expect("历史所有者必须先触发权威图细分");

    assert_eq!(refined.edges.len(), 4);
    let owner_parent = graph.edges[owner.0].parent_edge;
    let owner_ranges = refined
        .edges
        .iter()
        .filter(|edge| edge.parent_edge == owner_parent)
        .map(|edge| edge.parameter_range)
        .collect::<alloc::vec::Vec<_>>();
    assert_eq!(owner_ranges, alloc::vec![(0.0, 2.0), (2.0, 6.0), (6.0, 10.0)]);
}

#[test]
fn retained_brep_child_id_refines_its_stale_materialized_mapping() {
    let owner_face = face(IntersectionOperand::Target, 2);
    let tool_face = face(IntersectionOperand::Tool(0), 4);
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let owner = add_line(&mut graph, owner_face, tool_face, 0.0, "被后续切分的既有边");
    let mut topology = BRepTopology::new();
    let start = topology.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let end = topology.add_vertex(XYZ::new(6.0, 0.0, 0.0));
    let brep_edge = topology.add_edge(
        start,
        end,
        CurveGeometry::Line {
            start: XYZ::new(0.0, 0.0, 0.0),
            end: XYZ::new(6.0, 0.0, 0.0),
        },
        (20.0, 26.0),
    );
    let materialized = MaterializedIntersectionEdge::new(
        &graph.edges[owner.0],
        (0.0, 10.0),
        brep_edge,
        (20.0, 30.0),
        false,
        owner_face,
        FaceId(9),
    );

    let refined = refine_stale_mappings(&topology, &graph, &[materialized])
        .expect("缩短的保留 ID 边应可反映射")
        .expect("历史映射失效必须触发权威图重放");

    assert_eq!(refined.edges.len(), 2);
    assert_eq!(refined.edges[0].parameter_range, (0.0, 6.0));
    assert_eq!(refined.edges[1].parameter_range, (6.0, 10.0));
}

fn add_line(
    graph: &mut ExactIntersectionGraph,
    source: IntersectionFaceRef,
    tool: IntersectionFaceRef,
    y: f32,
    name: &str,
) -> crate::IntersectionEdgeId {
    graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: XYZ::new(0.0, y, 0.0),
                direction: XYZ::new(1.0, 0.0, 0.0),
            }),
            (0.0, 10.0),
            source,
            tool,
            String::from(name),
        )
        .expect("测试图边应有效")
}

fn face(operand: IntersectionOperand, index: usize) -> IntersectionFaceRef {
    IntersectionFaceRef {
        operand,
        face_id: FaceId(index),
    }
}
