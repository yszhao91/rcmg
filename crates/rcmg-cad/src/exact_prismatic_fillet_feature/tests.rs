use rcmg_core::XYZ;
use rcmg_topo::tessellation::tessellate_face;
use rcmg_topo::{
    CurveGeometry, EdgeId, ExactParameterFaceDomain, FaceId, PCurveDomainOptions, SurfaceGeometry,
    TessellationOptions, tessellate_brep,
};
use std::collections::HashMap;

use crate::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, execute_brep_boolean,
};
use crate::exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions};
use crate::{
    ExactBlendContinuity, ExactFeatureDefinition, ExactFeatureKernel, ExactFilletCornerMode,
    ExactFilletDefinition, ExactPrismaticFilletKernel, ExactProfileEdge, ExactProfileLoop,
    ExactProfileRegion, ExactRadiusLaw, ExactRadiusStation, ExactResolvedSubshape,
    ExactSubshapeReference, HoleCutterKind, HoleCutterParams, build_exact_hole_cutter,
    extrude_exact_regions,
};

mod concave;
mod corner_patch;
mod mixed_dihedral;

const TOLERANCE: f32 = 1.0e-5;
const HOLE_RADIUS: f32 = 5.0;
const HOLE_CENTERS: [[f32; 2]; 4] = [[12.0, 12.0], [68.0, 12.0], [68.0, 38.0], [12.0, 38.0]];
const PROFILE_HOLE_CENTERS: [[f32; 2]; 4] =
    [[-30.0, 15.0], [30.0, 15.0], [30.0, -15.0], [-30.0, -15.0]];

fn plain_prism() -> rcmg_topo::BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("直棱柱标架应有效");
    ExactPrimitiveFactory::cuboid(frame, [80.0, 50.0, 8.0], ExactPrimitiveOptions::default())
        .expect("直棱柱应构造成功")
}

fn perforated_prism() -> rcmg_topo::BRepTopology {
    let mut topology = plain_prism();
    for center in HOLE_CENTERS {
        let cutter = build_exact_hole_cutter(
            &HoleCutterParams {
                origin: XYZ::new(center[0], center[1], -2.0),
                direction: XYZ::new(0.0, 0.0, 1.0),
                diameter: HOLE_RADIUS * 2.0,
                depth: 12.0,
                tip_angle_degrees: 118.0,
                segments: 16,
                kind: HoleCutterKind::Simple,
                flat_end: true,
            },
            TOLERANCE,
        )
        .expect("通用圆柱孔刀应构造成功");
        topology = execute_brep_boolean(
            &topology,
            &cutter.bodies[0],
            ExactBooleanOperation::Difference,
            ExactAnalyticBooleanPipelineOptions::default(),
        )
        .expect("通孔精确布尔应成功")
        .topology;
    }
    topology
}

#[test]
fn disjoint_edges_support_one_shared_variable_radius_law() {
    for selected_count in 1..=2 {
        let topology = plain_prism();
        let selected_edges = outer_vertical_edges(&topology);
        assert_eq!(selected_edges.len(), 4);
        let selected = selected_edges
            .into_iter()
            .take(selected_count)
            .map(|edge| {
                ExactSubshapeReference::edge(&topology, edge, TOLERANCE)
                    .expect("不相邻直棱应可稳定引用")
            })
            .collect::<Vec<_>>();

        let result = ExactPrismaticFilletKernel::new(TOLERANCE)
            .expect("圆角内核应创建成功")
            .execute(
                &topology,
                &ExactFeatureDefinition::Fillet(ExactFilletDefinition {
                    edges: selected,
                    radius: ExactRadiusLaw::Stations(vec![
                        ExactRadiusStation {
                            parameter: 0.0,
                            radius: 2.0,
                        },
                        ExactRadiusStation {
                            parameter: 0.5,
                            radius: 3.0,
                        },
                        ExactRadiusStation {
                            parameter: 1.0,
                            radius: 4.0,
                        },
                    ]),
                    continuity: ExactBlendContinuity::TangentG1,
                    corner_mode: ExactFilletCornerMode::RollingBall,
                    tangent_propagation: false,
                }),
            )
            .unwrap_or_else(|error| panic!("{selected_count} 条边变半径失败: {error:?}"));

        result
            .topology
            .validate()
            .expect("多边变半径结果拓扑应有效");
        let loft_faces = result
            .topology
            .faces
            .iter()
            .filter(|face| matches!(face.surface, SurfaceGeometry::CurveLoft { .. }))
            .count();
        assert_eq!(
            loft_faces, selected_count,
            "每条选择边都应生成独立变半径过渡面"
        );
        let options = TessellationOptions {
            chord_tolerance: 0.05,
            max_curve_depth: 12,
        };
        for face in &result.topology.faces {
            let domain = ExactParameterFaceDomain::from_topology(&result.topology, face.id)
                .unwrap_or_else(|error| panic!("面 {:?} 参数域无效: {error:?}", face.id));
            tessellate_face(&result.topology, face.id, options).unwrap_or_else(|error| {
                panic!("面 {:?} 三角化失败: {error:?}; 参数域={domain:?}", face.id)
            });
        }
        tessellate_brep(&result.topology, options).expect("单边或多边变半径精确 B-Rep 应可网格化");
    }
}

fn outer_vertical_edges(topology: &rcmg_topo::BRepTopology) -> Vec<EdgeId> {
    topology
        .edges
        .iter()
        .filter(|edge| matches!(edge.curve, CurveGeometry::Line { .. }))
        .filter(|edge| {
            let start = topology.vertices[edge.start_vertex.0].point;
            let end = topology.vertices[edge.end_vertex.0].point;
            let delta = end - start;
            let at_x_boundary =
                |value: f32| value.abs() <= TOLERANCE || (value - 80.0).abs() <= TOLERANCE;
            let at_y_boundary =
                |value: f32| value.abs() <= TOLERANCE || (value - 50.0).abs() <= TOLERANCE;
            delta.x.abs() <= TOLERANCE
                && delta.y.abs() <= TOLERANCE
                && (delta.z.abs() - 8.0).abs() <= TOLERANCE
                && at_x_boundary(start.x)
                && at_x_boundary(end.x)
                && at_y_boundary(start.y)
                && at_y_boundary(end.y)
        })
        .map(|edge| edge.id)
        .collect()
}

fn assert_coherent_face_vertex_normals(mesh: &rcmg_topo::TessellatedBRep) {
    type VertexKey = (usize, u32, u32, u32);
    let mut sums = HashMap::<VertexKey, XYZ<f32>>::new();
    let mut face_normals = HashMap::<usize, XYZ<f32>>::new();
    for (triangle, face) in mesh.triangles.iter().zip(&mesh.triangle_faces) {
        let [a, b, c] = triangle.map(|index| mesh.vertices[index]);
        let weighted = (b - a).cross(c - a);
        if let Some(reference) = face_normals.get(&face.0) {
            assert!(
                reference.dot(weighted) >= -1.0e-8,
                "精确面 {} 包含与同面首个三角形反向的三角形: {:?}",
                face.0,
                [a, b, c],
            );
        } else {
            face_normals.insert(face.0, weighted);
        }
        for index in triangle {
            let point = mesh.vertices[*index];
            let key = (
                face.0,
                point.x.to_bits(),
                point.y.to_bits(),
                point.z.to_bits(),
            );
            sums.entry(key)
                .and_modify(|normal| *normal += weighted)
                .or_insert(weighted);
        }
    }
    for ((face, x, y, z), normal) in sums {
        assert!(
            normal.length() > 1.0e-8,
            "精确面 {face} 在顶点 ({}, {}, {}) 的三角形绕序导致法线抵消",
            f32::from_bits(x),
            f32::from_bits(y),
            f32::from_bits(z),
        );
    }
}

fn reversed_profile_line(
    name: &str,
    support_start: [f32; 2],
    support_end: [f32; 2],
) -> ExactProfileEdge {
    let support_start = XYZ::new(support_start[0], support_start[1], 0.0);
    let support_end = XYZ::new(support_end[0], support_end[1], 0.0);
    ExactProfileEdge {
        source_name: name.into(),
        start: support_end,
        end: support_start,
        curve: CurveGeometry::Line {
            start: support_start,
            end: support_end,
        },
        parameter_range: (1.0, 0.0),
    }
}

fn profile_arc(name: &str, center: [f32; 2], start_angle: f32, end_angle: f32) -> ExactProfileEdge {
    let center = XYZ::new(center[0], center[1], 0.0);
    let point =
        |angle: f32| center + XYZ::new(angle.cos() * HOLE_RADIUS, angle.sin() * HOLE_RADIUS, 0.0);
    ExactProfileEdge {
        source_name: name.into(),
        start: point(start_angle),
        end: point(end_angle),
        curve: CurveGeometry::CircularArc {
            center,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: HOLE_RADIUS,
            start_angle,
            end_angle,
        },
        parameter_range: (start_angle, end_angle),
    }
}

fn profile_hole(index: usize, center: [f32; 2]) -> ExactProfileLoop {
    let quarter = core::f32::consts::FRAC_PI_2;
    ExactProfileLoop {
        source_name: format!("hole/{index}"),
        edges: (0..4)
            .map(|arc| {
                profile_arc(
                    &format!("hole/{index}/{arc}"),
                    center,
                    -(arc as f32) * quarter,
                    -((arc + 1) as f32) * quarter,
                )
            })
            .collect(),
    }
}

#[test]
fn local_outer_edge_fillet_preserves_unrelated_cylindrical_hole_faces() {
    let topology = perforated_prism();
    let hole_faces = topology
        .faces
        .iter()
        .filter(|face| matches!(face.surface, SurfaceGeometry::Cylinder(_)))
        .map(|face| face.id)
        .collect::<Vec<_>>();
    assert_eq!(hole_faces.len(), 4);
    let end_faces = topology
        .faces
        .iter()
        .filter(|face| face.inner_loops.len() == 4)
        .map(|face| face.id)
        .collect::<Vec<_>>();
    assert_eq!(end_faces.len(), 2);
    let selected_edges = outer_vertical_edges(&topology);
    assert_eq!(selected_edges.len(), 4);
    let selected = selected_edges
        .into_iter()
        .map(|edge| {
            ExactSubshapeReference::edge(&topology, edge, TOLERANCE)
                .expect("外轮廓拉伸边应可稳定引用")
        })
        .collect::<Vec<_>>();
    let original_face_count = topology.faces.len();
    let shell = topology.solids[0].outer_shell;
    tessellate_brep(
        &topology,
        TessellationOptions {
            chord_tolerance: 0.05,
            max_curve_depth: 12,
        },
    )
    .expect("圆角前的四孔精确直棱柱应可网格化");
    let result = ExactPrismaticFilletKernel::new(TOLERANCE)
        .expect("圆角内核应创建成功")
        .execute(
            &topology,
            &ExactFeatureDefinition::Fillet(ExactFilletDefinition {
                edges: selected,
                radius: ExactRadiusLaw::Constant(4.0),
                continuity: ExactBlendContinuity::TangentG1,
                corner_mode: ExactFilletCornerMode::RollingBall,
                tangent_propagation: false,
            }),
        )
        .expect("无关圆柱孔面不应阻止局部外边圆角");

    result.topology.validate().expect("圆角结果拓扑引用应有效");
    assert_eq!(result.topology.faces.len(), original_face_count + 4);
    assert!(hole_faces.iter().all(|face_id| matches!(
        result.topology.faces[face_id.0].surface,
        SurfaceGeometry::Cylinder(_)
    )));
    let generated_faces = result
        .generated
        .iter()
        .filter(|reference| {
            matches!(
                reference.resolve(&result.topology),
                Ok(ExactResolvedSubshape::Face(_))
            )
        })
        .count();
    assert_eq!(generated_faces, 4);
    assert!(
        end_faces
            .iter()
            .all(|face| result.topology.faces[face.0].inner_loops.len() == 4)
    );
    assert!(
        hole_faces
            .iter()
            .all(|face| result.topology.shells[shell.0].faces.contains(face))
    );

    let tessellation_options = TessellationOptions {
        chord_tolerance: 0.05,
        max_curve_depth: 12,
    };
    for index in 0..result.topology.faces.len() {
        tessellate_face(&result.topology, FaceId(index), tessellation_options)
            .unwrap_or_else(|error| panic!("精确面 {index} 网格化失败: {error:?}"));
    }
    let mesh = tessellate_brep(&result.topology, tessellation_options)
        .expect("带四孔和四圆角的精确 B-Rep 应可真实网格化");
    assert!(!mesh.triangles.is_empty());
    assert!(mesh.triangles.iter().all(|triangle| {
        let points = triangle.map(|index| mesh.vertices[index]);
        points
            .into_iter()
            .all(|point| point.x.is_finite() && point.y.is_finite() && point.z.is_finite())
            && (points[1] - points[0])
                .cross(points[2] - points[0])
                .length()
                > 1.0e-8
    }));
}

#[test]
fn local_outer_edge_fillet_tessellates_with_curve_extrusion_arc_holes() {
    let outer = ExactProfileLoop {
        source_name: "outer".into(),
        edges: vec![
            reversed_profile_line("plate_top", [-40.0, 25.0], [40.0, 25.0]),
            reversed_profile_line("plate_left", [-40.0, -25.0], [-40.0, 25.0]),
            reversed_profile_line("plate_bottom", [40.0, -25.0], [-40.0, -25.0]),
            reversed_profile_line("plate_right", [40.0, 25.0], [40.0, -25.0]),
        ],
    };
    let extrusion = extrude_exact_regions(
        &[ExactProfileRegion {
            source_name: "region".into(),
            outer,
            holes: PROFILE_HOLE_CENTERS
                .into_iter()
                .enumerate()
                .map(|(index, center)| profile_hole(index, center))
                .collect(),
        }],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 8.0),
        TOLERANCE,
    )
    .expect("带四个圆弧孔环的精确区域应拉伸成功");
    let hole_faces = extrusion
        .edges
        .iter()
        .filter(|item| item.source_name.starts_with("hole/"))
        .map(|item| item.side_face)
        .collect::<Vec<_>>();
    assert_eq!(hole_faces.len(), 16);
    assert!(hole_faces.iter().all(|face| matches!(
        extrusion.topology.faces[face.0].surface,
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::CircularArc { .. },
            ..
        }
    )));
    let selected = extrusion
        .edges
        .iter()
        .filter(|item| item.source_name.starts_with("plate_"))
        .map(|item| {
            ExactSubshapeReference::edge(
                &extrusion.topology,
                item.vertical_start_edge.expect("Line轮廓必须生成真实纵边"),
                TOLERANCE,
            )
            .expect("外轮廓竖边应可稳定引用")
        })
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 4);
    let options = TessellationOptions {
        chord_tolerance: 0.05,
        max_curve_depth: 12,
    };
    tessellate_brep(&extrusion.topology, options).expect("圆角前的真实四圆弧孔环拉伸体应可网格化");
    let original_face_count = extrusion.topology.faces.len();
    let region = &extrusion.regions[0];
    let result = ExactPrismaticFilletKernel::new(TOLERANCE)
        .expect("圆角内核应创建成功")
        .execute(
            &extrusion.topology,
            &ExactFeatureDefinition::Fillet(ExactFilletDefinition {
                edges: selected,
                radius: ExactRadiusLaw::Constant(4.0),
                continuity: ExactBlendContinuity::TangentG1,
                corner_mode: ExactFilletCornerMode::RollingBall,
                tangent_propagation: false,
            }),
        )
        .expect("圆弧拉伸孔壁不应阻止局部外边圆角");

    result.topology.validate().expect("圆角结果拓扑引用应有效");
    assert_eq!(result.topology.faces.len(), original_face_count + 4);
    assert_eq!(
        result.topology.faces[region.base_face.0].inner_loops.len(),
        4
    );
    assert_eq!(
        result.topology.faces[region.top_face.0].inner_loops.len(),
        4
    );
    assert!(hole_faces.iter().all(|face| matches!(
        result.topology.faces[face.0].surface,
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::CircularArc { .. },
            ..
        }
    )));
    for index in 0..result.topology.faces.len() {
        tessellate_face(&result.topology, FaceId(index), options)
            .unwrap_or_else(|error| panic!("真实拉伸表达的精确面 {index} 网格化失败: {error:?}"));
        ExactParameterFaceDomain::from_topology(&result.topology, FaceId(index))
            .unwrap_or_else(|error| {
                panic!("真实拉伸表达的精确面 {index} 参数域构造失败: {error:?}")
            })
            .tessellate(PCurveDomainOptions {
                tolerance: options.chord_tolerance,
                max_depth: options.max_curve_depth as u8,
            })
            .unwrap_or_else(|error| panic!("真实拉伸表达的精确面 {index} 参数环失败: {error:?}"));
    }
    let mesh =
        tessellate_brep(&result.topology, options).expect("四圆弧孔环与四圆角组合应可完整网格化");
    assert!(!mesh.triangles.is_empty());
    assert!(mesh.triangles.iter().all(|triangle| {
        let points = triangle.map(|index| mesh.vertices[index]);
        points
            .into_iter()
            .all(|point| point.x.is_finite() && point.y.is_finite() && point.z.is_finite())
            && (points[1] - points[0])
                .cross(points[2] - points[0])
                .length()
                > 1.0e-8
    }));
    assert_coherent_face_vertex_normals(&mesh);
}
