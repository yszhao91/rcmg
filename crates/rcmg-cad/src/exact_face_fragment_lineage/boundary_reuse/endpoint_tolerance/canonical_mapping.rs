//! 已确证Line端点的native映射规范化；不改参数身份比较或权威图粒度。
use super::*;
use rcmg_topo::CurveGeometry;

/// 只准备会变化的短映射元数据；不克隆作者/拓扑，不修改输入。
/// Line↔Line且原映射Affine时，端点绑定使整条仿射对应仍由同一graph残差证书约束。
/// 任意Spline/周期曲线/Piecewise原映射保持，不凭端点推论其中段。
pub(super) fn plan(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    records: &[CertifiedBoundaryReuse],
    tolerance: f32,
) -> Result<Vec<(usize, CertifiedBoundaryReuse)>, FaceFragmentLineageError> {
    let mut planned = Vec::new();
    for (index, record) in records.iter().enumerate() {
        let edge = topology
            .get_edge(record.brep_edge)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let graph_edge = graph
            .edges
            .get(record.graph_edge.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if !record.has_affine_parameterization()
            || !matches!(&edge.curve, CurveGeometry::Line { .. })
            || !matches!(&graph_edge.curve, crate::ExactIntersectionCurve3::Line(_))
        {
            continue;
        }
        let native = |parameter| {
            let vertex = parameter_endpoint(edge, parameter, tolerance)?
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            if edge.start_vertex == edge.end_vertex {
                return Err(FaceFragmentLineageError::InvalidInput);
            }
            Ok(if vertex == edge.start_vertex {
                edge.parameter_range.0
            } else {
                edge.parameter_range.1
            })
        };
        let range = (
            native(record.brep_subrange.0)?,
            native(record.brep_subrange.1)?,
        );
        if range.0.to_bits() == record.brep_subrange.0.to_bits()
            && range.1.to_bits() == record.brep_subrange.1.to_bits()
        {
            continue;
        }
        let mut next = record.clone();
        if !next.retarget_brep_edge(record.brep_edge, range) {
            return Err(FaceFragmentLineageError::InvalidInput);
        }
        planned.push((index, next));
    }
    Ok(planned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ExactIntersectionCurve3, ExactLine, IntersectionFaceRef, IntersectionOperand,
        MaterializedIntersectionEdge,
    };
    use alloc::{format, vec};
    use rcmg_topo::FaceId;

    fn fixture(
        reverse: bool,
    ) -> (
        BRepTopology,
        ExactIntersectionGraph,
        Vec<MaterializedIntersectionEdge>,
    ) {
        let mut topology = BRepTopology::new();
        let a = topology.add_vertex(XYZ::new(0., 0., 0.));
        let b = topology.add_vertex(XYZ::new(1., 0., 0.));
        let edge = topology.add_edge(
            a,
            b,
            CurveGeometry::Line {
                start: XYZ::new(0., 0., 0.),
                end: XYZ::new(1., 0., 0.),
            },
            (0., 1.),
        );
        let mut range = (2.4795531e-6, 0.9999998);
        if reverse {
            range = (range.1, range.0);
        }
        let source = IntersectionFaceRef {
            operand: IntersectionOperand::Target,
            face_id: FaceId(0),
        };
        let mut graph = ExactIntersectionGraph::new(1e-5).unwrap();
        let at = graph
            .add_segment(
                ExactIntersectionCurve3::Line(ExactLine {
                    origin: XYZ::new(range.0, 0., 0.),
                    direction: XYZ::new(range.1 - range.0, 0., 0.),
                }),
                (0., 1.),
                source,
                IntersectionFaceRef {
                    operand: IntersectionOperand::Tool(0),
                    face_id: FaceId(0),
                },
                "原失败的实际native端点记录".into(),
            )
            .unwrap();
        let mapping = MaterializedIntersectionEdge::new(
            &graph.edges[at.0],
            (0., 1.),
            edge,
            range,
            false,
            source,
            FaceId(0),
        );
        (topology, graph, vec![mapping])
    }

    #[test]
    fn original_commit_then_active_owner_audit_share_canonical_line_endpoints_both_directions() {
        for reverse in [false, true] {
            let (mut topology, graph, mut records) = fixture(reverse);
            let old = records[0].clone();
            assert!(
                super::super::super::partial_edge_split_plan::collect(&topology, &records, 1e-5)
                    .unwrap()
                    .is_empty()
            );
            commit_reused_endpoint_tolerances(&mut topology, &graph, &mut records, 1e-5).unwrap();
            let expected = if reverse { (1., 0.) } else { (0., 1.) };
            assert_eq!(records[0].brep_subrange, expected);
            assert_eq!(records[0].graph_subrange, old.graph_subrange);
            assert_eq!(records[0].graph_edge, old.graph_edge);
            assert_eq!(records[0].brep_edge, old.brep_edge);
            assert_eq!(records[0].reversed, old.reversed);
            let result =
                super::super::super::materialized_owner_refinement::refine_active_mappings(
                    &topology,
                    &graph,
                    &records,
                    &[true],
                )
                .unwrap();
            assert!(
                result.is_none(),
                "实际所有者审计不得再按另一参数窗口拒绝原端点证书"
            );
        }
    }

    #[test]
    fn metadata_plan_is_atomic_and_original_graph_residual_still_rejects() {
        let (mut topology, mut graph, mut records) = fixture(false);
        let original = records.clone();
        let frozen = format!("{topology:?}");
        if let ExactIntersectionCurve3::Line(line) = &mut graph.edges[0].curve {
            line.origin.y = 1e-3;
        }
        let error = commit_reused_endpoint_tolerances(&mut topology, &graph, &mut records, 1e-5)
            .unwrap_err();
        assert!(matches!(
            error,
            FaceFragmentLineageError::BoundaryReuseResidual { .. }
        ));
        assert_eq!(records, original);
        assert_eq!(format!("{topology:?}"), frozen);
        let mut invalid = original[0].clone();
        invalid.brep_subrange = (0.25, 0.75);
        records.push(invalid);
        assert!(plan(&topology, &graph, &records, 1e-5).is_err());
        assert_eq!(
            records[0], original[0],
            "后项失败不得发布前项已准备的规范映射"
        );
    }

    #[test]
    fn piecewise_and_non_line_mappings_are_not_reinterpreted_by_endpoint_geometry() {
        let (topology, graph, mut records) = fixture(false);
        let range = records[0].brep_subrange;
        assert!(records[0].set_piecewise_parameterization(&[
            (0., range.0),
            (0.5, 0.5),
            (1., range.1)
        ]));
        assert!(!records[0].has_affine_parameterization());
        assert!(plan(&topology, &graph, &records, 1e-5).unwrap().is_empty());
        let (mut topology, graph, records) = fixture(false);
        topology.edges[0].curve = CurveGeometry::Arc {
            center: XYZ::new(0., 0., 0.),
            radius: 1.,
            start_angle: 0.,
            end_angle: core::f32::consts::TAU,
        };
        assert!(plan(&topology, &graph, &records, 1e-5).unwrap().is_empty());
    }

    #[test]
    fn real_partial_interval_is_not_relabelled_as_whole_owner() {
        let (topology, graph, mut records) = fixture(false);
        records[0].brep_subrange = (0.25, 0.75);
        assert!(plan(&topology, &graph, &records, 1e-5).is_err());
        assert_eq!(records[0].brep_subrange, (0.25, 0.75));
    }

    #[test]
    fn certified_negative_native_endpoint_keeps_owner_identity_without_registry_ulp_growth() {
        let (mut topology, mut graph, mut records) = fixture(false);
        let a = -1.9073487e-7_f32;
        if let ExactIntersectionCurve3::Line(line) = &mut graph.edges[0].curve {
            line.origin.x = a;
            line.direction.x = 1. - a;
        }
        assert!(records[0].retarget_brep_edge(EdgeId(0), (a, 1.)));
        commit_reused_endpoint_tolerances(&mut topology, &graph, &mut records, 1e-5).unwrap();
        assert_eq!(records[0].brep_subrange, (0., 1.));
        assert_eq!(records[0].brep_edge, EdgeId(0));
        assert!(
            super::super::super::materialized_owner_refinement::refine_active_mappings(
                &topology,
                &graph,
                &records,
                &[true],
            )
            .unwrap()
            .is_none()
        );
    }
    #[test]
    fn production_native_order_with_reversed_mapping_preserves_graph_endpoint_orientation() {
        let (mut topology, graph, mut records) = fixture(true);
        let old = records[0].clone();
        records[0] = MaterializedIntersectionEdge::new_from_graph_ordered_brep_parameters(
            &graph.edges[old.graph_edge.0],
            old.graph_subrange,
            old.brep_edge,
            old.brep_parameters_in_graph_order(),
            topology.edges[0].parameter_range,
            old.source_face,
            old.leaf_face,
        );
        assert!(records[0].brep_subrange.0 < records[0].brep_subrange.1);
        assert!(records[0].reversed);
        commit_reused_endpoint_tolerances(&mut topology, &graph, &mut records, 1e-5).unwrap();
        assert_eq!(records[0].brep_subrange, (0., 1.));
        assert!(records[0].reversed);
        assert_eq!(records[0].brep_parameter_from_graph(0.), Some(1.));
        assert_eq!(records[0].brep_parameter_from_graph(1.), Some(0.));
        assert_eq!(records[0].graph_edge, old.graph_edge);
        assert_eq!(records[0].brep_edge, old.brep_edge);
        assert!(
            super::super::super::materialized_owner_refinement::refine_active_mappings(
                &topology,
                &graph,
                &records,
                &[true],
            )
            .unwrap()
            .is_none()
        );
    }
}
