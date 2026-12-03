//! 同数量Loop不能证明谱系；负控由原Split和Region Owner实际产生两个无孔C形域。
use super::*;
use crate::exact_planar_pcurve::{populate_planar_face_pcurves, project_planar_curve};
use rcmg_topo::{
    EdgeSplitBudget, EdgeSplitRequest, EdgeSplitVertex, EdgeSplitVertexPoint, FaceSplitOccurrence,
    OrientedEdge, PlanarBRepRegion, PlanarBRepRegionFrame,
    assemble_planar_brep_regions_with_frames_in_place, split_brep_edges,
};
const TOL: f32 = 1e-5;
fn plane() -> PlaneSurface<f32> {
    PlaneSurface {
        origin: XYZ::new(0., 0., 0.),
        u_axis: XYZ::new(1., 0., 0.),
        v_axis: XYZ::new(0., 1., 0.),
    }
}
fn annulus() -> DirectBodySource {
    let mut t = BRepTopology::new();
    for [x, y] in [
        [0., 0.],
        [4., 0.],
        [4., 4.],
        [0., 4.],
        [1., 1.],
        [1., 3.],
        [3., 3.],
        [3., 1.],
    ] {
        t.add_vertex(XYZ::new(x, y, 0.));
    }
    let outer = t.add_loop(true);
    let hole = t.add_loop(false);
    for (ring, ids) in [(outer, [0, 1, 2, 3]), (hole, [4, 5, 6, 7])] {
        for (at, &a) in ids.iter().enumerate() {
            let b = ids[(at + 1) % ids.len()];
            let edge = t.add_edge(
                VertexId(a),
                VertexId(b),
                CurveGeometry::Line {
                    start: t.vertices[a].point,
                    end: t.vertices[b].point,
                },
                (0., 1.),
            );
            t.loops[ring.0].edges.push(OrientedEdge::forward(edge));
        }
    }
    let face = t.add_face(SurfaceGeometry::Plane(plane()), outer);
    t.faces[face.0].inner_loops.push(hole);
    populate_planar_face_pcurves(
        &mut t,
        face,
        plane().origin,
        plane().u_axis,
        plane().v_axis,
        TOL,
    )
    .unwrap();
    // 真实Source夹具必须由合法开放Shell拥有Face；裸Face不能通过原严格from_brep。
    let shell = t.add_shell(false);
    t.shells[shell.0].faces.push(face);
    let mut ids = 0;
    let source = DirectBodySource::from_brep(&t, TOL, &mut || {
        ids += 1;
        alloc::format!("annulus-{ids}")
    })
    .unwrap();
    let decoded = source.to_brep().unwrap();
    assert_eq!(
        decoded.roots,
        [rcmg_topo::ExactTopologyEntity::Shell(shell)]
    );
    assert_eq!(decoded.topology.shells[shell.0].faces, [face]);
    assert!(!decoded.topology.shells[shell.0].closed);
    source
}
fn uses(t: &BRepTopology, ids: &[usize]) -> Vec<FaceSplitOccurrence> {
    ids.iter()
        .enumerate()
        .map(|(at, &a)| {
            let b = ids[(at + 1) % ids.len()];
            let (edge, forward) = t
                .edges
                .iter()
                .find_map(|e| {
                    if e.start_vertex == VertexId(a) && e.end_vertex == VertexId(b) {
                        Some((e, true))
                    } else if e.start_vertex == VertexId(b) && e.end_vertex == VertexId(a) {
                        Some((e, false))
                    } else {
                        None
                    }
                })
                .expect("夹具只按确切VertexId引用真实原子Edge，不按坐标焊接");
            FaceSplitOccurrence {
                edge: if forward {
                    OrientedEdge::forward(edge.id)
                } else {
                    OrientedEdge::reversed(edge.id)
                },
                pcurve: project_planar_curve(&edge.curve, edge.parameter_range, plane(), TOL)
                    .unwrap(),
                parameter_range: edge.parameter_range,
            }
        })
        .collect()
}
fn edge(t: &mut BRepTopology, a: usize, b: usize) {
    t.add_edge(
        VertexId(a),
        VertexId(b),
        CurveGeometry::Line {
            start: t.vertices[a].point,
            end: t.vertices[b].point,
        },
        (0., 1.),
    );
}
#[test]
fn outer_plus_hole_to_two_holeless_regions_with_same_total_loop_count_has_no_identity_proof() {
    let source = annulus();
    let before = serde_json::to_vec(&source).unwrap();
    let mut t = source.to_brep().unwrap().topology;
    let original = [t.faces[0].outer_loop, t.faces[0].inner_loops[0]];
    for [x, y] in [[2., 0.], [2., 1.], [2., 3.], [2., 4.]] {
        t.add_vertex(XYZ::new(x, y, 0.));
    }
    // 原outer上下边、hole上下边均在真正native .5批切，复用明确的四个交点ID。
    let cuts = [
        (EdgeId(0), VertexId(8)),
        (EdgeId(2), VertexId(11)),
        (EdgeId(5), VertexId(10)),
        (EdgeId(7), VertexId(9)),
    ]
    .map(|(edge, vertex)| {
        (
            edge,
            [EdgeSplitVertexPoint {
                parameter: 0.5,
                vertex: EdgeSplitVertex::Existing(vertex),
            }],
        )
    });
    let requests = cuts
        .iter()
        .map(|(edge, points)| EdgeSplitRequest {
            edge: *edge,
            points,
        })
        .collect::<Vec<_>>();
    split_brep_edges(
        &mut t,
        &requests,
        &[],
        TOL,
        EdgeSplitBudget {
            max_input_elements: 4096,
            max_edges: 4,
            max_points: 4,
            max_new_vertices: 4096,
            max_loop_occurrences: 4096,
            max_pcurves: 4096,
        },
    )
    .unwrap();
    edge(&mut t, 8, 9);
    edge(&mut t, 10, 11);
    let regions = [
        PlanarBRepRegion {
            outer: uses(&t, &[0, 8, 9, 4, 5, 10, 11, 3]),
            inner: Vec::new(),
        },
        PlanarBRepRegion {
            outer: uses(&t, &[8, 1, 2, 11, 10, 6, 7, 9]),
            inner: Vec::new(),
        },
    ];
    let report = assemble_planar_brep_regions_with_frames_in_place(
        &mut t,
        &[FaceId(0)],
        &regions,
        &[PlanarBRepRegionFrame {
            plane: plane(),
            orientation: FaceOrientation::Forward,
        }; 2],
        4096,
        TOL,
    )
    .unwrap();
    assert_eq!(report.faces.len(), 2);
    assert!(
        report
            .faces
            .iter()
            .all(|id| t.faces[id.0].inner_loops.is_empty())
    );
    let outputs = report.loops.iter().flatten().copied().collect::<Vec<_>>();
    assert_eq!(original.len(), outputs.len());
    assert_eq!(report.created_loops.len(), 2);
    assert!(outputs.iter().all(|id| t.loops[id.0].is_outer));
    let error = loop_replacements(&original, &outputs).unwrap_err();
    assert!(
        matches!(error, Error::OpenShellPullUnsupported(_)),
        "{error:?}"
    );
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    // 此guard只读真实report且不接allocator；apply在此Err直接退出，未进入publish持久命名。
}
#[test]
fn region_report_reused_old_outer_and_hole_remain_the_same_ids_when_a_new_loop_is_added() {
    let source = annulus();
    let mut t = source.to_brep().unwrap().topology;
    let original = [t.faces[0].outer_loop, t.faces[0].inner_loops[0]];
    for [x, y] in [[0.25, 0.25], [0.25, 0.75], [0.75, 0.75], [0.75, 0.25]] {
        t.add_vertex(XYZ::new(x, y, 0.));
    }
    for (a, b) in [(8, 9), (9, 10), (10, 11), (11, 8)] {
        edge(&mut t, a, b);
    }
    let region = PlanarBRepRegion {
        outer: uses(&t, &[0, 1, 2, 3]),
        inner: vec![uses(&t, &[4, 5, 6, 7]), uses(&t, &[8, 9, 10, 11])],
    };
    let report = assemble_planar_brep_regions_with_frames_in_place(
        &mut t,
        &[FaceId(0)],
        &[region],
        &[PlanarBRepRegionFrame {
            plane: plane(),
            orientation: FaceOrientation::Forward,
        }],
        4096,
        TOL,
    )
    .unwrap();
    assert_ne!(report.faces, [FaceId(0)]);
    assert_eq!(&report.loops[0][..2], &original);
    assert_eq!(report.created_loops.len(), 1);
    let outputs = report.loops.iter().flatten().copied().collect::<Vec<_>>();
    assert!(loop_replacements(&original, &outputs).unwrap().is_empty());
    let duplicated = [original[0], original[1], original[1]];
    assert!(matches!(
        loop_replacements(&original, &duplicated),
        Err(Error::OpenShellPullUnsupported(_))
    ));
}
