use alloc::string::String;

use rcmg_core::XYZ;
use rcmg_topo::{PCurveDomainError, PCurveError, ParametricCurve2D};

use super::{DomainSampleDiagnostics, classify_interior_samples};
use crate::{
    ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine, FaceFragmentLineageError,
    IntersectionFaceRef, IntersectionOperand,
};

#[test]
fn domain_sampling_reports_authority_and_native_pcurve_domain() {
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let edge_id = graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: XYZ::ZERO,
                direction: XYZ::new(1.0, 0.0, 0.0),
            }),
            (-2.0, -1.0),
            IntersectionFaceRef {
                operand: IntersectionOperand::Target,
                face_id: rcmg_topo::FaceId(0),
            },
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: rcmg_topo::FaceId(0),
            },
            String::from("domain-regression"),
        )
        .expect("测试交线边应有效");
    let pcurve = ParametricCurve2D::AdaptivePolyline {
        parameters: alloc::vec![0.0, 1.0],
        points: alloc::vec![[0.0, 0.0], [1.0, 0.0]],
        max_deviation: 1.0e-6,
    };
    let mut samples = DomainSampleDiagnostics::default();

    let error = classify_interior_samples(
        &graph.edges[edge_id.0],
        &pcurve,
        (-2.0, -1.0),
        &[],
        &[],
        0.0,
        &mut samples,
    )
    .expect_err("域外参数必须产生结构化诊断");

    let FaceFragmentLineageError::BoundaryDomainSamplingDetailed(diagnostic) = error else {
        panic!("应返回域分类阶段诊断: {error:?}");
    };
    let authority = &graph.edges[edge_id.0];
    assert_eq!(diagnostic.graph_edge, edge_id);
    assert_eq!(diagnostic.parent_edge, authority.parent_edge);
    assert_eq!(diagnostic.strand_id, authority.strand_id);
    assert_eq!(diagnostic.source_name, "domain-regression");
    assert_eq!(
        diagnostic.source_native_domain_bits,
        Some([0.0_f32.to_bits(), 1.0_f32.to_bits()])
    );
    assert!(diagnostic.boundary_candidates.is_empty());
    assert!(matches!(
        diagnostic.error,
        PCurveDomainError::Curve {
            error: PCurveError::ParameterOutOfDomain,
            ..
        }
    ));
}
