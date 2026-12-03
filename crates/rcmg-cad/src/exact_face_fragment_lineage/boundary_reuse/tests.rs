use rcmg_topo::ParametricCurve2D;

use super::{curve_overlap::certify_parameter_curve_overlap, unique_match};
use crate::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use crate::{
    ExactAnalyticSurface, ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine,
    FaceFragmentLineage, IntersectionFaceRef, IntersectionMaterializeOptions,
    IntersectionOperand, build_face_intersection_chain, materialize_operand_intersections,
    materialize_operand_intersections_with_boundary_reuse,
    materialize_open_face_chain_on_face_auto,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, SurfaceGeometry};

fn line(origin: [f32; 2], direction: [f32; 2]) -> ParametricCurve2D {
    ParametricCurve2D::Line { origin, direction }
}

#[test]
fn collinear_line_overlap_preserves_forward_interval() {
    let overlap = certify_parameter_curve_overlap(
        &line([0.0, 0.0], [10.0, 0.0]),
        (0.0, 1.0),
        &line([0.0, 0.0], [10.0, 0.0]),
        (0.0, 1.0),
        0.0,
        1.0e-6,
    )
    .expect("求交不应失败")
    .expect("同向共线段应重叠");
    assert_eq!(overlap.first, (0.0, 1.0));
    assert_eq!(overlap.second, (0.0, 1.0));
    assert!(!overlap.reversed);
}

#[test]
fn collinear_line_overlap_records_reversed_direction() {
    let overlap = certify_parameter_curve_overlap(
        &line([0.0, 0.0], [10.0, 0.0]),
        (0.0, 1.0),
        &line([10.0, 0.0], [-10.0, 0.0]),
        (0.0, 1.0),
        0.0,
        1.0e-6,
    )
    .expect("求交不应失败")
    .expect("反向共线段应重叠");
    assert!(overlap.reversed);
}

#[test]
fn collinear_line_overlap_returns_exact_partial_subranges() {
    let overlap = certify_parameter_curve_overlap(
        &line([0.0, 0.0], [10.0, 0.0]),
        (0.0, 1.0),
        &line([5.0, 0.0], [10.0, 0.0]),
        (0.0, 1.0),
        0.0,
        1.0e-6,
    )
    .expect("求交不应失败")
    .expect("部分共线段应重叠");
    assert!((overlap.first.0 - 0.5).abs() <= 1.0e-6);
    assert!((overlap.first.1 - 1.0).abs() <= 1.0e-6);
    assert!((overlap.second.0 - 0.0).abs() <= 1.0e-6);
    assert!((overlap.second.1 - 0.5).abs() <= 1.0e-6);
}

#[test]
fn parallel_line_outside_tolerance_is_rejected() {
    let overlap = certify_parameter_curve_overlap(
        &line([0.0, 0.0], [10.0, 0.0]),
        (0.0, 1.0),
        &line([0.0, 2.0e-5], [10.0, 0.0]),
        (0.0, 1.0),
        0.0,
        1.0e-6,
    )
    .expect("拒绝不应产生求值错误");
    assert!(overlap.is_none());
}

#[test]
fn disjoint_affine_domains_do_not_create_an_out_of_domain_overlap() {
    let bounded = ParametricCurve2D::AdaptivePolyline {
        parameters: vec![10.0, 11.0],
        points: vec![[10.0, 0.0], [11.0, 0.0]],
        max_deviation: 1.0e-7,
    };
    let disjoint = line([0.0, 0.0], [1.0, 0.0]);

    let overlap = certify_parameter_curve_overlap(
        &bounded,
        (10.0, 11.0),
        &disjoint,
        (0.0, 1.0),
        0.0,
        1.0e-6,
    )
    .expect("空区间必须被拒绝，而不是在有界曲线域外求值");

    assert!(overlap.is_none());
}

#[test]
fn multiple_boundary_matches_are_rejected_as_ambiguous() {
    let edge = crate::IntersectionEdgeId(9);
    let error = unique_match(edge, vec![1_u8, 2_u8]).expect_err("多重边界匹配必须拒绝");
    assert_eq!(
        error,
        crate::FaceFragmentLineageError::AmbiguousBoundaryReuse(edge)
    );
}

#[test]
fn circular_overlap_unwraps_across_parameter_seam() {
    let first = ParametricCurve2D::CircularArc {
        center: [0.0, 0.0],
        radius: 2.0,
    };
    let second = first.clone();
    let overlap = certify_parameter_curve_overlap(
        &first,
        (5.5, 7.0),
        &second,
        (5.5 - core::f32::consts::TAU, 7.0 - core::f32::consts::TAU),
        0.0,
        1.0e-6,
    )
    .expect("圆弧接缝求交不应失败")
    .expect("跨接缝的同圆弧应重叠");
    assert!((overlap.first.0 - 5.5).abs() <= 1.0e-6);
    assert!((overlap.first.1 - 7.0).abs() <= 1.0e-6);
}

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

fn boundary_graph(
    face_id: FaceId,
    start: XYZ<f32>,
    end: XYZ<f32>,
) -> (ExactIntersectionGraph, crate::FaceIntersectionChain) {
    let source_face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id,
    };
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let edge = graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: start,
                direction: end - start,
            }),
            (0.0, 1.0),
            source_face,
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: FaceId(0),
            },
            String::from("诊断名称不得参与边界复用"),
        )
        .expect("边界测试线应加入交线图");
    let chain = build_face_intersection_chain(&graph, source_face, &[edge])
        .expect("边界测试链应有效");
    (graph, chain)
}

#[test]
fn full_graph_interval_reuses_transactionally_split_brep_subedge() {
    let (mut topology, face_id, surface) = plate();
    let (graph, chain) = boundary_graph(
        face_id,
        XYZ::new(2.0, 0.0, 1.0),
        XYZ::new(8.0, 0.0, 1.0),
    );
    let lineage = FaceFragmentLineage::new(chain.face);
    let previous_faces = topology.faces.len();
    let previous_edges = topology.edges.len();

    let resolution = lineage
        .resolve_boundary_reuse(
            &mut topology,
            &graph,
            &chain,
            surface,
            &mut alloc::vec::Vec::new(),
            IntersectionMaterializeOptions::default(),
        )
        .expect("边界中段应认证并切出可复用子边");
    let super::super::BoundaryReuseResolution::Reused(records) = &resolution else {
        panic!("完整 graph 区间应直接复用边界子边，实际为 {resolution:?}");
    };

    assert_eq!(records.len(), 1);
    assert_eq!(records[0].graph_edge, chain.edges[0]);
    assert_eq!(topology.faces.len(), previous_faces);
    assert_eq!(topology.edges.len(), previous_edges + 2);
    assert_eq!(
        topology.edges[records[0].brep_edge.0].parameter_range,
        records[0].brep_subrange
    );
    topology.validate().expect("事务式边界切边后拓扑应有效");
}

#[test]
fn whole_shared_leaf_boundary_is_one_certified_reuse() {
    let (mut topology, face_id, surface) = plate();
    let (split_graph, split_chain) = boundary_graph(
        face_id,
        XYZ::new(5.0, 0.0, 1.0),
        XYZ::new(5.0, 10.0, 1.0),
    );
    let previous_face_count = topology.faces.len();
    materialize_open_face_chain_on_face_auto(
        &mut topology,
        &split_graph,
        &split_chain,
        face_id,
        surface,
        IntersectionMaterializeOptions::default(),
    )
    .expect("首条链应产生两个共享分割边的叶子面");
    let mut descendants = alloc::vec![face_id];
    descendants.extend((previous_face_count..topology.faces.len()).map(FaceId));
    let mut lineage = FaceFragmentLineage::new(split_chain.face);
    lineage
        .replace_descendant(face_id, &descendants)
        .expect("分割后的叶子谱系应有效");

    let (coincident_graph, coincident_chain) = boundary_graph(
        face_id,
        XYZ::new(5.0, 0.0, 1.0),
        XYZ::new(5.0, 10.0, 1.0),
    );
    let resolution = lineage
        .resolve_boundary_reuse(
            &mut topology,
            &coincident_graph,
            &coincident_chain,
            surface,
            &mut alloc::vec::Vec::new(),
            IntersectionMaterializeOptions::default(),
        )
        .expect("同一拓扑边在相邻叶子中的重复 occurrence 不应形成歧义");
    let super::super::BoundaryReuseResolution::Reused(records) = resolution else {
        panic!("完整共享边界应直接产生复用证书");
    };

    assert_eq!(records.len(), 1);
    assert_eq!(records[0].graph_subrange, coincident_graph.edges[0].parameter_range);
    topology.validate().expect("共享边界复用后拓扑应保持有效");
}

#[test]
fn partial_graph_overlap_refines_graph_without_mutating_brep() {
    let (mut topology, face_id, surface) = plate();
    let (graph, chain) = boundary_graph(
        face_id,
        XYZ::new(-5.0, 0.0, 1.0),
        XYZ::new(5.0, 0.0, 1.0),
    );
    let lineage = FaceFragmentLineage::new(chain.face);
    let previous_edges = topology.edges.len();

    let resolution = lineage
        .resolve_boundary_reuse(
            &mut topology,
            &graph,
            &chain,
            surface,
            &mut alloc::vec::Vec::new(),
            IntersectionMaterializeOptions::default(),
        )
        .expect("部分重叠应先切分权威图边");
    let super::super::BoundaryReuseResolution::RefinedGraph(refined) = &resolution else {
        panic!("部分 graph 区间必须先返回细分图，实际为 {resolution:?}");
    };

    assert_eq!(topology.edges.len(), previous_edges);
    assert_eq!(refined.edges.len(), 2);
    assert!(refined
        .edges
        .iter()
        .all(|edge| edge.parent_edge == graph.edges[0].parent_edge));
    refined.validate().expect("部分重叠细分图应有效");
}

#[test]
fn certified_operand_entry_reuses_boundary_without_splitting_face() {
    let (topology, face_id, _) = plate();
    let (graph, _) = boundary_graph(
        face_id,
        XYZ::new(2.0, 0.0, 1.0),
        XYZ::new(8.0, 0.0, 1.0),
    );
    let mut default_candidate = topology.clone();
    assert!(materialize_operand_intersections(
        &mut default_candidate,
        &graph,
        IntersectionOperand::Target,
        IntersectionMaterializeOptions::default(),
    )
    .is_err());
    assert_eq!(default_candidate.faces.len(), topology.faces.len());
    assert_eq!(default_candidate.edges.len(), topology.edges.len());

    let mut certified_candidate = topology.clone();
    let result = materialize_operand_intersections_with_boundary_reuse(
        &mut certified_candidate,
        &graph,
        IntersectionOperand::Target,
        IntersectionMaterializeOptions::default(),
    )
    .expect("显式认证入口应复用既有边界");

    assert_eq!(certified_candidate.faces.len(), topology.faces.len());
    assert_eq!(certified_candidate.edges.len(), topology.edges.len() + 2);
    assert_eq!(result.reused_edges.len(), 1);
    assert_eq!(result.edges.len(), 1);
    assert_eq!(result.chains.len(), 1);
    assert_eq!(result.chains[0].reused_edges.len(), 1);
    certified_candidate.validate().expect("复用后拓扑应有效");
}
