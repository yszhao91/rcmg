//! 不同二面角多边圆角与闭壳拓扑不变量回归。

use std::collections::{HashMap, HashSet};

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, SurfaceGeometry, TessellationOptions,
    VertexId, tessellate_brep,
};

use crate::{
    ExactBlendContinuity, ExactFeatureDefinition, ExactFeatureKernel, ExactFilletCornerMode,
    ExactFilletDefinition, ExactPrismaticFilletKernel, ExactProfileEdge, ExactProfileLoop,
    ExactProfileRegion, ExactRadiusLaw, ExactRadiusStation, ExactResolvedSubshape,
    ExactSubshapeReference, extrude_exact_regions,
};

use super::super::fillet_geometry;

const TOLERANCE: f32 = 1.0e-5;

fn mixed_dihedral_prism() -> (BRepTopology, [EdgeId; 2]) {
    let points = [
        [0.0, 0.0],
        [60.0, 0.0],
        [74.0, 24.0],
        [43.0, 57.0],
        [0.0, 41.0],
    ];
    let outer = ExactProfileLoop {
        source_name: "mixed-angle-outer".into(),
        edges: (0..points.len())
            .map(|index| {
                let next = (index + 1) % points.len();
                profile_line(&format!("edge/{index}"), points[index], points[next])
            })
            .collect(),
    };
    let extrusion = extrude_exact_regions(
        &[ExactProfileRegion {
            source_name: "mixed-angle-region".into(),
            outer,
            holes: Vec::new(),
        }],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 18.0),
        TOLERANCE,
    )
    .expect("不同二面角凸轮廓应可拉伸");
    let edge = |name: &str| {
        extrusion
            .edges
            .iter()
            .find(|item| item.source_name == name)
            .expect("命名轮廓边应存在")
            .vertical_start_edge
            .expect("Line轮廓必须生成真实纵边")
    };
    let selected = [edge("edge/0"), edge("edge/2")];
    let first = fillet_geometry(&extrusion.topology, selected[0], 2.0, TOLERANCE)
        .expect("第一条凸棱应可分析");
    let second = fillet_geometry(&extrusion.topology, selected[1], 2.0, TOLERANCE)
        .expect("第二条凸棱应可分析");
    assert!(
        (first.interior_angle - second.interior_angle).abs() > 0.05,
        "回归输入必须包含真正不同的二面角"
    );
    (extrusion.topology, selected)
}

fn profile_line(name: &str, start: [f32; 2], end: [f32; 2]) -> ExactProfileEdge {
    let start = XYZ::new(start[0], start[1], 0.0);
    let end = XYZ::new(end[0], end[1], 0.0);
    ExactProfileEdge {
        source_name: name.into(),
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0.0, 1.0),
    }
}

#[test]
fn constant_radius_supports_disjoint_edges_with_different_dihedral_angles() {
    let (topology, edges) = mixed_dihedral_prism();
    let result = execute(&topology, edges, ExactRadiusLaw::Constant(2.0));

    assert_closed_genus_zero_shell(&result.topology);
    assert_eq!(generated_face_count(&result), 2);
    assert_eq!(
        result
            .topology
            .faces
            .iter()
            .filter(|face| matches!(face.surface, SurfaceGeometry::Cylinder(_)))
            .count(),
        2
    );
}

#[test]
fn variable_radius_supports_disjoint_edges_with_different_dihedral_angles() {
    let (topology, edges) = mixed_dihedral_prism();
    let result = execute(
        &topology,
        edges,
        ExactRadiusLaw::Stations(vec![
            ExactRadiusStation {
                parameter: 0.0,
                radius: 1.5,
            },
            ExactRadiusStation {
                parameter: 0.45,
                radius: 2.25,
            },
            ExactRadiusStation {
                parameter: 1.0,
                radius: 3.0,
            },
        ]),
    );

    assert_closed_genus_zero_shell(&result.topology);
    assert_eq!(generated_face_count(&result), 2);
    assert_eq!(
        result
            .topology
            .faces
            .iter()
            .filter(|face| matches!(face.surface, SurfaceGeometry::CurveLoft { .. }))
            .count(),
        2
    );
}

fn execute(
    topology: &BRepTopology,
    edges: [EdgeId; 2],
    radius: ExactRadiusLaw,
) -> crate::ExactFeatureKernelResult {
    let references = edges.map(|edge| {
        ExactSubshapeReference::edge(topology, edge, TOLERANCE).expect("选择边应可建立稳定引用")
    });
    ExactPrismaticFilletKernel::new(TOLERANCE)
        .expect("圆角内核应创建成功")
        .execute(
            topology,
            &ExactFeatureDefinition::Fillet(ExactFilletDefinition {
                edges: references.into_iter().collect(),
                radius,
                continuity: ExactBlendContinuity::TangentG1,
                corner_mode: ExactFilletCornerMode::RollingBall,
                tangent_propagation: false,
            }),
        )
        .unwrap_or_else(|error| panic!("不同二面角多边圆角应成功: {error:?}"))
}

fn generated_face_count(result: &crate::ExactFeatureKernelResult) -> usize {
    result
        .generated
        .iter()
        .filter(|reference| {
            matches!(
                reference.resolve(&result.topology),
                Ok(ExactResolvedSubshape::Face(_))
            )
        })
        .count()
}

pub(super) fn assert_closed_genus_zero_shell(topology: &BRepTopology) {
    topology.validate().expect("圆角结果拓扑引用应有效");
    assert_eq!(topology.shells.len(), 1, "回归体应保持一个外壳");
    let shell = &topology.shells[0];
    let mut edge_uses = HashMap::<EdgeId, usize>::new();
    let mut used_vertices = HashSet::<VertexId>::new();
    for &face_id in &shell.faces {
        let face = &topology.faces[face_id.0];
        for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let occurrences = &topology.loops[loop_id.0].edges;
            assert!(occurrences.len() >= 3, "每个面环至少应有三条边");
            for index in 0..occurrences.len() {
                let current = occurrences[index];
                let next = occurrences[(index + 1) % occurrences.len()];
                assert_eq!(
                    oriented_end(topology, current.edge_id, current.orientation),
                    oriented_start(topology, next.edge_id, next.orientation),
                    "面 {face_id:?} 的边环必须首尾连续"
                );
                *edge_uses.entry(current.edge_id).or_default() += 1;
                let edge = &topology.edges[current.edge_id.0];
                used_vertices.insert(edge.start_vertex);
                used_vertices.insert(edge.end_vertex);
                assert_eq!(
                    topology
                        .pcurves
                        .iter()
                        .filter(|pcurve| {
                            pcurve.face_id == face_id
                                && pcurve.loop_id == loop_id
                                && pcurve.edge_index == index
                                && pcurve.edge_id == current.edge_id
                        })
                        .count(),
                    1,
                    "每个面边关联必须恰好有一条 PCurve"
                );
            }
        }
    }
    assert!(
        edge_uses.values().all(|uses| *uses == 2),
        "闭合流形外壳中的每条有效边必须恰好被两张面使用: {edge_uses:?}"
    );
    let euler =
        used_vertices.len() as isize - edge_uses.len() as isize + shell.faces.len() as isize;
    assert_eq!(euler, 2, "无孔单实体外壳必须保持欧拉特征 V-E+F=2");
    tessellate_brep(
        topology,
        TessellationOptions {
            chord_tolerance: 0.05,
            max_curve_depth: 12,
        },
    )
    .expect("满足拓扑不变量的圆角体还必须可网格化");
}

fn oriented_start(
    topology: &BRepTopology,
    edge_id: EdgeId,
    orientation: EdgeOrientation,
) -> VertexId {
    let edge = &topology.edges[edge_id.0];
    match orientation {
        EdgeOrientation::Forward => edge.start_vertex,
        EdgeOrientation::Reversed => edge.end_vertex,
    }
}

fn oriented_end(
    topology: &BRepTopology,
    edge_id: EdgeId,
    orientation: EdgeOrientation,
) -> VertexId {
    let edge = &topology.edges[edge_id.0];
    match orientation {
        EdgeOrientation::Forward => edge.end_vertex,
        EdgeOrientation::Reversed => edge.start_vertex,
    }
}
