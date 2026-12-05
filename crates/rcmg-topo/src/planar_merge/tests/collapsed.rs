//! 已获证退化闭行走保留原拓扑身份，由平面材料投影统一排除面积贡献。
use super::*;
use crate::pcurve_domain::{
    ParameterBoundaryAssignmentError, ParameterInnerBoundary, assign_face_inner_boundaries,
    project_face_inner_boundaries,
};
use crate::tessellation::{tessellate_brep, tessellate_face};
mod projection;

#[test]
fn point_inner_boundary_keeps_identity_and_is_assigned_inside_outside_or_ambiguous() {
    let (source, _) = with_collapsed_excursion(true);
    let before = format!("{source:?}");
    let id = source.faces[0].inner_loops[0];
    let point = source.vertices[1].point;
    let records = project_face_inner_boundaries(&source, FaceId(0)).unwrap();
    assert!(
        matches!(records.as_slice(), [ParameterInnerBoundary::DeclaredPoint {
        loop_id, vertex_id: VertexId(1), ..
    }] if *loop_id == id)
    );
    let separator = |left: f32, right: f32| {
        let points = [
            [left, point.y - 0.25],
            [right, point.y - 0.25],
            [right, point.y + 0.25],
            [left, point.y + 0.25],
        ];
        ExactParameterLoop {
            segments: (0..4)
                .map(|i| {
                    let a = points[i];
                    let b = points[(i + 1) % 4];
                    OrientedPCurveSegment {
                        curve: ParametricCurve2D::Line {
                            origin: a,
                            direction: [b[0] - a[0], b[1] - a[1]],
                        },
                        parameter_range: (0., 1.),
                        reversed: false,
                    }
                })
                .collect(),
        }
    };
    let options = crate::PCurveDomainOptions::default();
    assert_eq!(
        assign_face_inner_boundaries(
            &source,
            FaceId(0),
            &separator(point.x - 0.25, point.x + 0.25),
            0.,
            options
        )
        .unwrap(),
        vec![id]
    );
    assert!(
        assign_face_inner_boundaries(
            &source,
            FaceId(0),
            &separator(point.x + 1., point.x + 2.),
            0.,
            options
        )
        .unwrap()
        .is_empty()
    );
    assert_eq!(
        assign_face_inner_boundaries(
            &source,
            FaceId(0),
            &separator(point.x, point.x + 0.25),
            0.,
            options
        ),
        Err(ParameterBoundaryAssignmentError::Ambiguous(id))
    );
    assert_eq!(
        format!("{source:?}"),
        before,
        "归属查询不能改写原拓扑或pcurve"
    );
}

fn with_collapsed_excursion(marked: bool) -> (BRepTopology, [EdgeId; 2]) {
    let mut source = pair();
    let vertex = VertexId(1);
    let point = source.vertices[vertex.0].point;
    let added = core::array::from_fn(|_| {
        let edge = source.add_edge(
            vertex,
            vertex,
            CurveGeometry::Line {
                start: point,
                end: point + XYZ::new(0.0, 3e-7, 0.0),
            },
            (0.0, 1.0),
        );
        source.edges[edge.0].degenerate = marked;
        edge
    });
    // 复现原边界计划提取出的独立退化闭行走，不能只测已附在外环的短枝。
    let loop_id = source.add_loop(false);
    source.faces[0].inner_loops.push(loop_id);
    source.loops[loop_id.0].edges = added.map(OrientedEdge::forward).to_vec();
    for (index, edge_id) in added.into_iter().enumerate() {
        source.add_pcurve(BRepPCurve {
            face_id: FaceId(0),
            loop_id,
            edge_index: index,
            edge_id,
            curve: ParametricCurve2D::Nurbs {
                degree: 1,
                control_points: vec![[point.x, point.y]; 2],
                weights: vec![1.0; 2],
                knots: vec![0.0, 0.0, 1.0, 1.0],
            },
            parameter_range: (0.0, 1.0),
        });
    }
    (source, added)
}

#[test]
fn certified_point_boundary_keeps_native_records_without_becoming_a_material_hole() {
    let (source, added) = with_collapsed_excursion(true);
    let before = format!("{source:?}");
    let result = merge_planar_brep_faces(
        &source,
        &[
            ExactTopologyEntity::Face(FaceId(0)),
            ExactTopologyEntity::Face(FaceId(1)),
        ],
        &[EdgeId(0)],
        options(),
        &mut XY,
    )
    .unwrap();
    assert_eq!(format!("{source:?}"), before);
    assert_eq!(result.topology.faces.len(), 1);
    assert_eq!(result.topology.faces[0].inner_loops.len(), 1);
    assert!(
        ExactParameterFaceDomain::from_topology(&result.topology, FaceId(0))
            .unwrap()
            .holes
            .is_empty()
    );
    assert_eq!(result.topology.edges.len(), 8);
    for old in added {
        let new = result.unchanged.edges[old.0].expect("未选择的退化边仍须有原身份映射");
        let edge = &result.topology.edges[new.0];
        assert!(edge.degenerate);
        assert_eq!(edge.start_vertex, edge.end_vertex);
        match (&edge.curve, &source.edges[old.0].curve) {
            (
                CurveGeometry::Line { start: a, end: b },
                CurveGeometry::Line { start: c, end: d },
            ) => {
                assert_eq!((a, b), (c, d));
            }
            _ => panic!("夹具原生直线不能被替换成其它曲线"),
        }
        let original = source.pcurves.iter().find(|p| p.edge_id == old).unwrap();
        let current = result
            .topology
            .pcurves
            .iter()
            .find(|p| p.edge_id == new)
            .unwrap();
        assert_eq!(current.curve, original.curve);
        assert_eq!(current.parameter_range, original.parameter_range);
    }
    result.topology.validate().unwrap();
    let triangles =
        tessellate_face(&result.topology, FaceId(0), TessellationOptions::default()).unwrap();
    let area: f32 = triangles
        .iter()
        .map(|p| (p[1] - p[0]).cross(p[2] - p[0]).length() * 0.5)
        .sum();
    assert!(
        (area - 2.0).abs() < 1e-6,
        "原2×1m材料域不因退化边界改变面积"
    );
}

#[test]
fn zero_area_without_the_existing_degenerate_certificate_is_still_rejected() {
    let (source, _) = with_collapsed_excursion(false);
    assert!(
        merge_planar_brep_faces(
            &source,
            &[
                ExactTopologyEntity::Face(FaceId(0)),
                ExactTopologyEntity::Face(FaceId(1))
            ],
            &[EdgeId(0)],
            options(),
            &mut XY,
        )
        .is_err()
    );
}

#[test]
fn equal_coordinates_of_independent_point_boundaries_never_authorize_vertex_welding() {
    let (mut source, added) = with_collapsed_excursion(true);
    let alias = source.add_vertex(source.vertices[1].point);
    for old in added {
        source.edges[old.0].start_vertex = alias;
        source.edges[old.0].end_vertex = alias;
    }
    let before = format!("{source:?}");
    let result = merge_planar_brep_faces(
        &source,
        &[
            ExactTopologyEntity::Face(FaceId(0)),
            ExactTopologyEntity::Face(FaceId(1)),
        ],
        &[EdgeId(0)],
        options(),
        &mut XY,
    )
    .unwrap();
    assert_eq!(format!("{source:?}"), before);
    assert_ne!(
        result.unchanged.vertices[1],
        result.unchanged.vertices[alias.0]
    );
    assert!(result.unchanged.vertices[1].is_some());
    assert!(result.unchanged.vertices[alias.0].is_some());
}

#[test]
fn point_boundary_with_corrupt_pcurve_is_a_typed_error_in_both_material_and_mesh_paths() {
    let (mut source, added) = with_collapsed_excursion(true);
    let pcurve = source
        .pcurves
        .iter_mut()
        .find(|p| p.edge_id == added[0])
        .unwrap();
    let ParametricCurve2D::Nurbs { weights, .. } = &mut pcurve.curve else {
        panic!()
    };
    weights.clear();
    assert!(matches!(
        ExactParameterFaceDomain::from_topology(&source, FaceId(0)),
        Err(PCurveDomainError::Curve {
            error: PCurveError::InvalidNurbsLayout,
            ..
        })
    ));
    let error = tessellate_face(&source, FaceId(0), TessellationOptions::default()).unwrap_err();
    assert!(matches!(
        error,
        TessellationError::ParameterDomain(PCurveDomainError::Curve {
            error: PCurveError::InvalidNurbsLayout,
            ..
        })
    ));
    let error = tessellate_brep(&source, TessellationOptions::default()).unwrap_err();
    let TessellationError::Face { face_id, source } = error else {
        panic!("整BRep网格入口必须保留面上下文: {error:?}")
    };
    assert_eq!(face_id, FaceId(0));
    assert!(matches!(
        *source,
        TessellationError::ParameterDomain(PCurveDomainError::Curve {
            error: PCurveError::InvalidNurbsLayout,
            ..
        })
    ));
}
