//! 独立矩形边界/内部反例，只走真实准备消费者与原解析边界证书。

use alloc::string::String;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, SurfaceGeometry};

use super::super::{OperandIntersectionPreparation, prepare_operand_intersections};
use crate::{
    ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine, FaceIntersectionChainError,
    IntersectionFaceRef, IntersectionMaterializeOptions, IntersectionOperand,
    OperandIntersectionMaterializeError,
    exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions},
    extract_operand_face_chains,
};

fn plate() -> (BRepTopology, IntersectionFaceRef) {
    let frame = ExactPrimitiveFrame::from_xy(XYZ::ZERO, XYZ::new(1., 0., 0.), XYZ::new(0., 1., 0.))
        .unwrap();
    let topology =
        ExactPrimitiveFactory::cuboid(frame, [10., 10., 1.], ExactPrimitiveOptions::default())
            .unwrap();
    let face_id = topology.faces.iter().find(|face| matches!(face.surface, SurfaceGeometry::Plane(plane) if plane.origin.z == 1. && plane.u_axis.cross(plane.v_axis).z.abs() > 0.9)).unwrap().id;
    (
        topology,
        IntersectionFaceRef {
            operand: IntersectionOperand::Target,
            face_id,
        },
    )
}

fn segment(
    graph: &mut ExactIntersectionGraph,
    face: IntersectionFaceRef,
    first: XYZ<f32>,
    last: XYZ<f32>,
    counterpart: usize,
) {
    graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: first,
                direction: last - first,
            }),
            (0., 1.),
            face,
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: FaceId(counterpart),
            },
            String::from("来源名称不能用于决定共边配对"),
        )
        .unwrap();
}

fn duplicated_ring(face: IntersectionFaceRef, inset: f32) -> ExactIntersectionGraph {
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    let points = [
        XYZ::new(inset, inset, 1.),
        XYZ::new(10. - inset, inset, 1.),
        XYZ::new(10. - inset, 10. - inset, 1.),
        XYZ::new(inset, 10. - inset, 1.),
    ];
    for side in 0..4 {
        for occurrence in 0..2 {
            segment(
                &mut graph,
                face,
                points[side],
                points[(side + 1) % 4],
                side * 2 + occurrence,
            );
        }
    }
    assert_eq!(
        extract_operand_face_chains(&graph, face.operand),
        Err(FaceIntersectionChainError::InvalidEdgeSet)
    );
    graph
}

#[test]
fn whole_boundary_reuses_every_original_provenance_without_tangent_pairing() {
    let (topology, face) = plate();
    let graph = duplicated_ring(face, 0.);
    let before_graph = graph.clone();
    let before_topology = alloc::format!("{topology:?}");
    let prepared = prepare_operand_intersections(
        &topology,
        &graph,
        face.operand,
        IntersectionMaterializeOptions::default(),
        true,
    )
    .unwrap();
    let OperandIntersectionPreparation::Prepared(prepared) = prepared else {
        panic!("完整原边界无需细分新图");
    };
    assert_eq!(prepared.chains.len(), 8);
    assert_eq!(prepared.prearranged_reuse.len(), 8);
    for edge in &graph.edges {
        let records = prepared
            .prearranged_reuse
            .iter()
            .filter(|record| record.graph_edge == edge.id)
            .collect::<alloc::vec::Vec<_>>();
        assert_eq!(records.len(), 1);
        let record = records[0];
        assert_eq!(record.parent_edge, edge.parent_edge);
        assert_eq!(record.strand_id, edge.strand_id);
        assert_eq!(
            (record.first_face, record.second_face),
            (edge.first_face, edge.second_face)
        );
        assert_eq!(record.graph_subrange, edge.parameter_range);
        assert_eq!(record.source_face, face);
    }
    for pair in graph.edges.as_chunks::<2>().0 {
        let mappings = pair
            .iter()
            .map(|edge| {
                prepared
                    .prearranged_reuse
                    .iter()
                    .find(|record| record.graph_edge == edge.id)
                    .unwrap()
                    .brep_edge
            })
            .collect::<alloc::vec::Vec<_>>();
        assert_eq!(mappings[0], mappings[1]);
    }
    assert_eq!(graph, before_graph);
    assert_eq!(alloc::format!("{topology:?}"), before_topology);
    assert!(matches!(
        prepare_operand_intersections(
            &topology,
            &graph,
            face.operand,
            IntersectionMaterializeOptions::default(),
            false
        ),
        Err(OperandIntersectionMaterializeError::ChainExtraction(
            FaceIntersectionChainError::InvalidEdgeSet
        ))
    ));
}

fn rejected(topology: &BRepTopology, graph: &ExactIntersectionGraph, operand: IntersectionOperand) {
    let graph_before = graph.clone();
    let topology_before = alloc::format!("{topology:?}");
    assert!(matches!(
        prepare_operand_intersections(
            topology,
            graph,
            operand,
            IntersectionMaterializeOptions::default(),
            true
        ),
        Err(OperandIntersectionMaterializeError::ChainExtraction(
            FaceIntersectionChainError::InvalidEdgeSet
        ))
    ));
    assert_eq!(*graph, graph_before);
    assert_eq!(alloc::format!("{topology:?}"), topology_before);
}

#[test]
fn genuinely_internal_ambiguous_ring_still_rejects() {
    let (topology, face) = plate();
    rejected(&topology, &duplicated_ring(face, 1.), face.operand);
}

#[test]
fn one_uncovered_internal_branch_keeps_original_failure() {
    let (topology, face) = plate();
    let mut graph = duplicated_ring(face, 0.);
    segment(
        &mut graph,
        face,
        XYZ::new(0., 0., 1.),
        XYZ::new(5., 5., 1.),
        99,
    );
    rejected(&topology, &graph, face.operand);
}

#[test]
fn one_partly_covered_native_interval_keeps_original_failure() {
    let (topology, face) = plate();
    let mut graph = duplicated_ring(face, 0.);
    segment(
        &mut graph,
        face,
        XYZ::new(0., 0., 1.),
        XYZ::new(0., 12., 1.),
        99,
    );
    rejected(&topology, &graph, face.operand);
}
