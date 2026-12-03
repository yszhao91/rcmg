//! 商业准入使用的通用精确圆角与倒角参数化语料。

use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::exact_standard_feature_kernels::register_standard_exact_feature_kernels;
use rcmg_cad::{
    ExactBlendContinuity, ExactChamferDefinition, ExactChamferMode, ExactFeatureDefinition,
    ExactFeatureError, ExactFeatureRegistry, ExactFilletCornerMode, ExactFilletDefinition,
    ExactRadiusLaw, ExactRadiusStation, ExactSubshapeReference,
};
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, ExactBRepValidationOptions, validate_exact_brep,
};

const TOLERANCE: f32 = 1.0e-5;

fn registry() -> ExactFeatureRegistry {
    let mut registry = ExactFeatureRegistry::new();
    register_standard_exact_feature_kernels(&mut registry, TOLERANCE)
        .expect("标准精确特征内核应可注册");
    registry
}

fn prism(width: f32, depth: f32, height: f32) -> BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("棱柱标架应有效");
    ExactPrimitiveFactory::cuboid(
        frame,
        [width, depth, height],
        ExactPrimitiveOptions::default(),
    )
    .expect("棱柱应构造成功")
}

fn vertical_edges(topology: &BRepTopology, height: f32) -> Vec<EdgeId> {
    topology
        .edges
        .iter()
        .filter(|edge| matches!(edge.curve, CurveGeometry::Line { .. }))
        .filter(|edge| {
            let start = topology.vertices[edge.start_vertex.0].point;
            let end = topology.vertices[edge.end_vertex.0].point;
            let delta = end - start;
            delta.x.abs() <= TOLERANCE
                && delta.y.abs() <= TOLERANCE
                && (delta.z.abs() - height).abs() <= TOLERANCE
        })
        .map(|edge| edge.id)
        .collect()
}

fn edge_reference(topology: &BRepTopology, edge: EdgeId) -> ExactSubshapeReference {
    ExactSubshapeReference::edge(topology, edge, TOLERANCE).expect("棱柱直边应可创建稳定引用")
}

fn corner_edges(topology: &BRepTopology) -> Vec<EdgeId> {
    let vertex = topology.edges[0].start_vertex;
    let mut edges = topology
        .edges
        .iter()
        .filter(|edge| edge.start_vertex == vertex || edge.end_vertex == vertex)
        .map(|edge| edge.id)
        .collect::<Vec<_>>();
    edges.sort_by_key(|edge| edge.0);
    edges
}

fn assert_valid_result(
    case: &str,
    input: &BRepTopology,
    result: rcmg_cad::ExactFeatureKernelResult,
) {
    result
        .topology
        .validate()
        .unwrap_or_else(|error| panic!("{case}: B-Rep 无效: {error:?}"));
    let audit = result
        .audit
        .as_ref()
        .unwrap_or_else(|| panic!("{case}: 注册表必须附带实体审计证明"));
    let topology_report = validate_exact_brep(
        &result.topology,
        ExactBRepValidationOptions {
            parameter_tolerance: TOLERANCE,
            ..ExactBRepValidationOptions::default()
        },
    );
    assert!(
        audit.is_valid(),
        "{case}: 严格实体审计失败: {:#?}\n精确拓扑报告: {topology_report:#?}",
        audit.issues,
    );
    assert_eq!(result.topology.solids.len(), 1, "{case}: 应保持单一实体");
    assert!(
        result.topology.shells[result.topology.solids[0].outer_shell.0].closed,
        "{case}: 外壳必须闭合"
    );
    assert!(!result.generated.is_empty(), "{case}: 必须报告生成子形");
    assert!(!result.deleted.is_empty(), "{case}: 必须报告被替换边");
    assert_ne!(
        result.topology.faces.len(),
        input.faces.len(),
        "{case}: 特征必须实际改变拓扑"
    );
}

fn fillet(edge: ExactSubshapeReference, radius: ExactRadiusLaw) -> ExactFeatureDefinition {
    fillet_edges(vec![edge], radius)
}

fn fillet_edges(
    edges: Vec<ExactSubshapeReference>,
    radius: ExactRadiusLaw,
) -> ExactFeatureDefinition {
    ExactFeatureDefinition::Fillet(ExactFilletDefinition {
        edges,
        radius,
        continuity: ExactBlendContinuity::TangentG1,
        corner_mode: ExactFilletCornerMode::RollingBall,
        tangent_propagation: false,
    })
}

#[test]
fn constant_fillet_chamfer_corpus_covers_30_cases() {
    let registry = registry();
    let mut executed = 0;
    for case in 0..11 {
        let height = 8.0 + case as f32 * 0.1;
        let topology = prism(40.0 + case as f32, 28.0, height);
        let edges = vertical_edges(&topology, height);
        assert_eq!(edges.len(), 4);
        let definition = fillet(
            edge_reference(&topology, edges[case % edges.len()]),
            ExactRadiusLaw::Constant(0.6 + case as f32 * 0.04),
        );
        let result = registry
            .execute(&topology, &definition)
            .unwrap_or_else(|error| panic!("constant/fillet/{case}: {error:?}"));
        assert_valid_result(&format!("constant/fillet/{case}"), &topology, result);
        executed += 1;

        let topology = prism(36.0, 24.0 + case as f32 * 0.4, height);
        let edges = vertical_edges(&topology, height);
        let mode = match case % 3 {
            0 => ExactChamferMode::EqualDistance(0.5 + case as f32 * 0.02),
            1 => ExactChamferMode::TwoDistances(0.45, 0.7 + case as f32 * 0.01),
            _ => ExactChamferMode::DistanceAngle(0.55, core::f32::consts::FRAC_PI_4),
        };
        let definition = ExactFeatureDefinition::Chamfer(ExactChamferDefinition {
            edges: vec![edge_reference(&topology, edges[case % edges.len()])],
            mode,
            flip: case % 2 == 1,
            tangent_propagation: false,
        });
        let result = registry
            .execute(&topology, &definition)
            .unwrap_or_else(|error| panic!("constant/chamfer/{case}: {error:?}"));
        assert_valid_result(&format!("constant/chamfer/{case}"), &topology, result);
        executed += 1;
    }

    for selected_count in [2, 4] {
        let topology = prism(42.0, 29.0, 9.0);
        let edges = vertical_edges(&topology, 9.0);
        let definition = fillet_edges(
            edges
                .into_iter()
                .take(selected_count)
                .map(|edge| edge_reference(&topology, edge))
                .collect(),
            ExactRadiusLaw::Constant(1.1),
        );
        let result = registry
            .execute(&topology, &definition)
            .unwrap_or_else(|error| panic!("multi/fillet/disjoint/{selected_count}: {error:?}"));
        assert_valid_result(
            &format!("multi/fillet/disjoint/{selected_count}"),
            &topology,
            result,
        );
        executed += 1;
    }

    for (case, radius) in [0.8, 1.2].into_iter().enumerate() {
        let topology = prism(38.0, 27.0, 8.5);
        let edges = corner_edges(&topology);
        assert_eq!(edges.len(), 3);
        let definition = fillet_edges(
            edges
                .into_iter()
                .map(|edge| edge_reference(&topology, edge))
                .collect(),
            ExactRadiusLaw::Constant(radius),
        );
        let result = registry
            .execute(&topology, &definition)
            .unwrap_or_else(|error| panic!("multi/fillet/trihedral/{case}: {error:?}"));
        assert_valid_result(&format!("multi/fillet/trihedral/{case}"), &topology, result);
        executed += 1;
    }

    for (case, selected_count) in [2, 3, 4, 2].into_iter().enumerate() {
        let topology = prism(39.0, 26.0, 9.0);
        let edges = vertical_edges(&topology, 9.0);
        let definition = ExactFeatureDefinition::Chamfer(ExactChamferDefinition {
            edges: edges
                .into_iter()
                .take(selected_count)
                .map(|edge| edge_reference(&topology, edge))
                .collect(),
            mode: match case {
                0 => ExactChamferMode::EqualDistance(0.7),
                1 => ExactChamferMode::TwoDistances(0.6, 0.9),
                2 => ExactChamferMode::DistanceAngle(0.65, core::f32::consts::FRAC_PI_4),
                _ => ExactChamferMode::TwoDistances(0.55, 0.85),
            },
            flip: case == 3,
            tangent_propagation: false,
        });
        let result = registry
            .execute(&topology, &definition)
            .unwrap_or_else(|error| panic!("multi/chamfer/{case}: {error:?}"));
        assert_valid_result(&format!("multi/chamfer/{case}"), &topology, result);
        executed += 1;
    }
    assert_eq!(executed, 30);
}

#[test]
fn variable_and_failure_boundary_corpus_covers_20_cases() {
    let registry = registry();
    let mut executed = 0;
    for case in 0..10 {
        let height = 10.0 + case as f32 * 0.2;
        let topology = prism(44.0, 30.0, height);
        let edges = vertical_edges(&topology, height);
        let selected_count = case % edges.len() + 1;
        let definition = fillet_edges(
            edges
                .into_iter()
                .take(selected_count)
                .map(|edge| edge_reference(&topology, edge))
                .collect(),
            ExactRadiusLaw::Stations(vec![
                ExactRadiusStation {
                    parameter: 0.0,
                    radius: 0.7 + case as f32 * 0.02,
                },
                ExactRadiusStation {
                    parameter: 0.5,
                    radius: 1.0 + case as f32 * 0.03,
                },
                ExactRadiusStation {
                    parameter: 1.0,
                    radius: 1.3 + case as f32 * 0.04,
                },
            ]),
        );
        let result = registry
            .execute(&topology, &definition)
            .unwrap_or_else(|error| panic!("variable/fillet/{case}: {error:?}"));
        assert_valid_result(&format!("variable/fillet/{case}"), &topology, result);
        executed += 1;
    }

    let topology = prism(30.0, 20.0, 8.0);
    let edge = edge_reference(&topology, vertical_edges(&topology, 8.0)[0]);
    let two_edge_setback = fillet_edges(
        corner_edges(&topology)
            .into_iter()
            .take(2)
            .map(|edge| edge_reference(&topology, edge))
            .collect(),
        ExactRadiusLaw::Constant(1.0),
    );
    let invalid_cases = vec![
        fillet(edge, ExactRadiusLaw::Constant(0.0)),
        two_edge_setback,
        fillet(edge, ExactRadiusLaw::Constant(50.0)),
        fillet(
            edge,
            ExactRadiusLaw::Stations(vec![
                ExactRadiusStation {
                    parameter: 0.2,
                    radius: 1.0,
                },
                ExactRadiusStation {
                    parameter: 1.0,
                    radius: 1.0,
                },
            ]),
        ),
        ExactFeatureDefinition::Fillet(ExactFilletDefinition {
            edges: vec![edge],
            radius: ExactRadiusLaw::Constant(1.0),
            continuity: ExactBlendContinuity::CurvatureG2,
            corner_mode: ExactFilletCornerMode::RollingBall,
            tangent_propagation: false,
        }),
        ExactFeatureDefinition::Fillet(ExactFilletDefinition {
            edges: vec![edge],
            radius: ExactRadiusLaw::Constant(1.0),
            continuity: ExactBlendContinuity::TangentG1,
            corner_mode: ExactFilletCornerMode::RollingBall,
            tangent_propagation: true,
        }),
        ExactFeatureDefinition::Chamfer(ExactChamferDefinition {
            edges: vec![edge],
            mode: ExactChamferMode::EqualDistance(0.0),
            flip: false,
            tangent_propagation: false,
        }),
        ExactFeatureDefinition::Chamfer(ExactChamferDefinition {
            edges: vec![edge],
            mode: ExactChamferMode::TwoDistances(1.0, -1.0),
            flip: false,
            tangent_propagation: false,
        }),
        ExactFeatureDefinition::Chamfer(ExactChamferDefinition {
            edges: vec![edge],
            mode: ExactChamferMode::DistanceAngle(1.0, 0.0),
            flip: false,
            tangent_propagation: false,
        }),
        ExactFeatureDefinition::Chamfer(ExactChamferDefinition {
            edges: vec![edge],
            mode: ExactChamferMode::EqualDistance(50.0),
            flip: false,
            tangent_propagation: false,
        }),
    ];
    for (case, definition) in invalid_cases.into_iter().enumerate() {
        let error = registry
            .execute(&topology, &definition)
            .expect_err("失败边界必须返回确定性错误");
        if case == 2 {
            assert!(
                matches!(&error, ExactFeatureError::Kernel { code, .. } if code == "FILLET_RADIUS_LIMIT"),
                "超限圆角必须返回 FILLET_RADIUS_LIMIT，实际为 {error:?}"
            );
        }
        assert!(
            matches!(
                error,
                ExactFeatureError::InvalidInput | ExactFeatureError::Kernel { .. }
            ),
            "failure/{case}: 非预期错误 {error:?}"
        );
        executed += 1;
    }
    assert_eq!(executed, 20);
}
