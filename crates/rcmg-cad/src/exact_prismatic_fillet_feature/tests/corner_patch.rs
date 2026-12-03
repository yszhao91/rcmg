//! 共点相邻边 rolling-ball 角补片回归。

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, ParametricCurve2D, SurfaceGeometry};

use crate::exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions};
use crate::{
    ExactBlendContinuity, ExactFeatureDefinition, ExactFeatureError, ExactFeatureKernel,
    ExactFilletCornerMode, ExactFilletDefinition, ExactPrismaticFilletKernel, ExactRadiusLaw,
    ExactSubshapeReference,
};

use super::{TOLERANCE, mixed_dihedral::assert_closed_genus_zero_shell, plain_prism};

#[test]
fn axis_aligned_three_edges_create_closed_spherical_patch() {
    let topology = plain_prism();
    assert_trihedral_patch(&topology, XYZ::new(80.0, 50.0, 8.0));
}

#[test]
fn rotated_three_edges_create_closed_spherical_patch() {
    let (topology, corner) = rotated_prism();
    assert_trihedral_patch(&topology, corner);
}

#[test]
fn axis_aligned_two_edges_safely_reject_unverified_g1_setback() {
    let topology = plain_prism();
    assert_two_edge_setback(&topology, XYZ::new(80.0, 50.0, 8.0));
}

#[test]
fn rotated_two_edges_safely_reject_unverified_g1_setback() {
    let (topology, corner) = rotated_prism();
    assert_two_edge_setback(&topology, corner);
}

fn assert_trihedral_patch(topology: &BRepTopology, corner: XYZ<f32>) {
    let edges = incident_linear_edges(topology, corner);
    assert_eq!(edges.len(), 3, "立方体角点必须恰好关联三条直边");
    let original_faces = topology.faces.len();

    let result = execute(topology, &edges)
        .unwrap_or_else(|error| panic!("三边共点 rolling-ball 圆角应成功: {error:?}"));

    assert_eq!(result.topology.faces.len(), original_faces + 4);
    assert_eq!(
        result
            .topology
            .faces
            .iter()
            .filter(|face| matches!(face.surface, SurfaceGeometry::Cylinder(_)))
            .count(),
        3,
        "三条圆角边必须各生成一张圆柱过渡面"
    );
    let sphere_faces = result
        .topology
        .faces
        .iter()
        .filter(|face| matches!(face.surface, SurfaceGeometry::Sphere(_)))
        .collect::<Vec<_>>();
    assert_eq!(sphere_faces.len(), 1, "三面角必须生成唯一球面补片");
    assert_eq!(
        result.topology.loops[sphere_faces[0].outer_loop.0]
            .edges
            .len(),
        3,
        "球面补片必须由三条圆柱截面圆弧闭合"
    );
    assert_sphere_boundary_chart_is_regular(&result.topology);
    assert_closed_genus_zero_shell(&result.topology);
}

fn assert_sphere_boundary_chart_is_regular(topology: &BRepTopology) {
    let (face_id, sphere) = topology
        .faces
        .iter()
        .enumerate()
        .find_map(|(index, face)| match face.surface {
            SurfaceGeometry::Sphere(surface) => Some((rcmg_topo::FaceId(index), surface)),
            _ => None,
        })
        .expect("三面角结果必须包含球面补片");
    let pcurves = topology
        .pcurves
        .iter()
        .filter(|pcurve| pcurve.face_id == face_id)
        .collect::<Vec<_>>();
    assert_eq!(pcurves.len(), 3, "球面三角的三条边必须各有唯一 PCurve");
    for pcurve in pcurves {
        let ParametricCurve2D::AdaptivePolyline { points, .. } = &pcurve.curve else {
            panic!("球面角补片必须使用自适应参数折线")
        };
        assert!(
            points
                .iter()
                .all(|uv| sphere.derivative_u(uv[0], uv[1]).length() > TOLERANCE),
            "球面边界 PCurve 不得经过经度参数极点"
        );
    }
}

fn rotated_prism() -> (BRepTopology, XYZ<f32>) {
    let origin = XYZ::new(12.0, -8.0, 20.0);
    let x_axis = XYZ::new(1.0, 1.0, 1.0).normalize();
    let y_axis = XYZ::new(1.0, -1.0, 0.0).normalize();
    let z_axis = x_axis.cross(y_axis).normalize();
    let frame = ExactPrimitiveFrame::from_xy(origin, x_axis, y_axis).expect("旋转直棱柱标架应有效");
    let topology =
        ExactPrimitiveFactory::cuboid(frame, [80.0, 50.0, 8.0], ExactPrimitiveOptions::default())
            .expect("旋转直棱柱应构造成功");
    let diagonal = x_axis + y_axis + z_axis;
    let corner = topology
        .vertices
        .iter()
        .max_by(|first, second| {
            first
                .point
                .dot(diagonal)
                .total_cmp(&second.point.dot(diagonal))
        })
        .expect("旋转直棱柱必须包含顶点")
        .point;
    (topology, corner)
}

fn assert_two_edge_setback(topology: &BRepTopology, corner: XYZ<f32>) {
    let edges = incident_linear_edges(topology, corner);
    assert_eq!(edges.len(), 3, "三面角必须恰好关联三条直边");
    let snapshot = topology_snapshot(topology);
    let error = execute(topology, &edges[..2]).expect_err("未完成定向认证的 G1 setback 必须拒绝");
    match error {
        ExactFeatureError::Kernel { code, message } => {
            assert_eq!(code, "FILLET_CORNER_SETBACK_G1_VALIDATION");
            assert!(message.contains("无折叠"));
        }
        other => panic!("应返回结构化 G1 setback 认证错误，实际为 {other:?}"),
    }
    assert_eq!(
        topology_snapshot(topology),
        snapshot,
        "失败不得修改输入拓扑"
    );
}

#[test]
fn tangent_g1_two_edge_request_does_not_publish_unverified_patch() {
    let topology = plain_prism();
    let corner = XYZ::new(80.0, 50.0, 8.0);
    let edges = incident_linear_edges(&topology, corner);
    let snapshot = topology_snapshot(&topology);
    assert!(execute(&topology, &edges[..2]).is_err());
    assert_eq!(topology_snapshot(&topology), snapshot);
}
#[test]
fn invalid_two_edge_setback_rolls_back_transaction() {
    let mut topology = plain_prism();
    let corner = XYZ::new(80.0, 50.0, 8.0);
    let edges = incident_linear_edges(&topology, corner);
    let closure = edges[2];
    let closure_edge = topology.edges[closure.0].clone();
    topology.edges[closure.0].curve = CurveGeometry::CircularArc {
        center: corner,
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 1.0,
        start_angle: 0.0,
        end_angle: 1.0,
    };
    let snapshot = topology_snapshot(&topology);

    let error = execute(&topology, &edges[..2]).expect_err("非直线闭合边必须使 setback 事务失败");
    match error {
        ExactFeatureError::Kernel { code, .. } => {
            assert_eq!(code, "FILLET_CORNER_SETBACK_EDGE")
        }
        other => panic!("应返回结构化角补片错误，实际为 {other:?}"),
    }
    assert_eq!(
        topology_snapshot(&topology),
        snapshot,
        "失败必须保持输入 B-Rep 不变"
    );
    assert_eq!(
        topology.edges[closure.0].start_vertex,
        closure_edge.start_vertex
    );
    assert_eq!(
        topology.edges[closure.0].end_vertex,
        closure_edge.end_vertex
    );
}

fn incident_linear_edges(topology: &BRepTopology, point: XYZ<f32>) -> Vec<EdgeId> {
    topology
        .edges
        .iter()
        .filter(|edge| matches!(edge.curve, CurveGeometry::Line { .. }))
        .filter(|edge| {
            [edge.start_vertex, edge.end_vertex]
                .into_iter()
                .any(|vertex| (topology.vertices[vertex.0].point - point).length() <= TOLERANCE)
        })
        .map(|edge| edge.id)
        .collect()
}

fn execute(
    topology: &BRepTopology,
    edges: &[EdgeId],
) -> Result<crate::ExactFeatureKernelResult, ExactFeatureError> {
    ExactPrismaticFilletKernel::new(TOLERANCE)?.execute(
        topology,
        &ExactFeatureDefinition::Fillet(ExactFilletDefinition {
            edges: edges
                .iter()
                .map(|edge| {
                    ExactSubshapeReference::edge(topology, *edge, TOLERANCE)
                        .expect("角点选择边应可建立稳定引用")
                })
                .collect(),
            radius: ExactRadiusLaw::Constant(3.0),
            continuity: ExactBlendContinuity::TangentG1,
            corner_mode: ExactFilletCornerMode::RollingBall,
            tangent_propagation: false,
        }),
    )
}

fn topology_snapshot(
    topology: &BRepTopology,
) -> (usize, usize, usize, usize, usize, Vec<XYZ<f32>>) {
    (
        topology.vertices.len(),
        topology.edges.len(),
        topology.loops.len(),
        topology.faces.len(),
        topology.pcurves.len(),
        topology
            .vertices
            .iter()
            .map(|vertex| vertex.point)
            .collect(),
    )
}
