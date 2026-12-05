use super::*;
use rcmg_topo::{EdgeOrientation, FaceSplitOccurrence, OrientedEdge, SurfaceGeometry};

#[test]
fn reparameterized_fragments_rejoin_with_all_sources_and_only_real_copy_evidence() {
    let mut candidate = super::super::tests::cuboid_result();
    candidate.topology.vertices.pop();
    check_rejoin(candidate);
}

#[test]
fn native_circular_boundaries_survive_planar_cap_rejoin() {
    use core::f32::consts::{PI, TAU};
    use rcmg_core::XYZ;
    let mut t = BRepTopology::new();
    let p = XYZ::new(1., 0., 0.);
    let q = XYZ::new(-1., 0., 0.);
    let a = t.add_vertex(p);
    let b = t.add_vertex(q);
    let divider = t.add_edge(a, b, CurveGeometry::Line { start: p, end: q }, (0., 1.));
    for (start, end, lo, hi) in [(a, b, 0., PI), (b, a, PI, TAU)] {
        t.add_edge(
            start,
            end,
            CurveGeometry::CircularArc {
                center: XYZ::new(0., 0., 0.),
                normal: XYZ::new(0., 0., 1.),
                reference_direction: XYZ::new(1., 0., 0.),
                radius: 1.,
                start_angle: lo,
                end_angle: hi,
            },
            (lo, hi),
        );
    }
    for edges in [
        vec![
            OrientedEdge::forward(EdgeId(1)),
            OrientedEdge::reversed(divider),
        ],
        vec![
            OrientedEdge::forward(divider),
            OrientedEdge::forward(EdgeId(2)),
        ],
    ] {
        let ring = t.add_loop(true);
        t.loops[ring.0].edges = edges;
        let face = t.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), ring);
        crate::exact_planar_pcurve::populate_planar_face_pcurves(
            &mut t,
            face,
            XYZ::new(0., 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
            1e-6,
        )
        .unwrap();
    }
    let old = alloc::format!("{t:?}");
    let r = merge_planar_brep_faces(
        &t,
        &[
            ExactTopologyEntity::Face(FaceId(0)),
            ExactTopologyEntity::Face(FaceId(1)),
        ],
        &[divider],
        PlanarBRepMergeOptions {
            max_entries: 4096,
            root_policy: ExactBRepRootPolicy::RequireSolidOwner,
        },
        &mut Projection(1e-6),
    )
    .unwrap();
    assert_eq!(alloc::format!("{t:?}"), old);
    assert_eq!((r.topology.faces.len(), r.topology.edges.len()), (1, 2));
    assert!(
        r.topology
            .edges
            .iter()
            .all(|e| matches!(e.curve, CurveGeometry::CircularArc { .. }))
    );
    assert_eq!(r.face_origins, vec![vec![FaceId(0), FaceId(1)]]);
}

fn check_rejoin(mut candidate: ExactBrepBooleanResult) {
    let t = &mut candidate.topology;
    let before = (t.faces.len(), t.edges.len(), t.loops.len());
    let face = t
        .faces
        .iter()
        .find(|f| matches!(f.surface, SurfaceGeometry::Plane(_)))
        .unwrap()
        .id;
    let ring = &t.loops[t.faces[face.0].outer_loop.0];
    let start = |at: usize| {
        let use_ = ring.edges[at];
        let e = &t.edges[use_.edge_id.0];
        if use_.orientation == EdgeOrientation::Forward {
            e.start_vertex
        } else {
            e.end_vertex
        }
    };
    let (a, b) = (start(0), start(ring.edges.len() / 2));
    let (p, q) = (t.vertices[a.0].point, t.vertices[b.0].point);
    let SurfaceGeometry::Plane(plane) = t.faces[face.0].surface else {
        panic!("plane")
    };
    let curve = CurveGeometry::Line { start: p, end: q };
    let pcurve = Projection(1e-6).project(&curve, (0., 1.), plane).unwrap();
    let diagonal = t.add_edge(a, b, curve, (0., 1.));
    let split = rcmg_topo::split_brep_face_by_open_chain(
        t,
        face,
        &[FaceSplitOccurrence {
            edge: OrientedEdge::forward(diagonal),
            pcurve,
            parameter_range: (0., 1.),
        }],
        &[],
    )
    .unwrap();
    let new_frame = PlaneSurface {
        origin: plane.origin + plane.u_axis * 4. + plane.v_axis * 8.,
        u_axis: plane.u_axis * -2.,
        v_axis: plane.v_axis * -4.,
    };
    t.faces[split.second_face.0].surface = SurfaceGeometry::Plane(new_frame);
    // Frame改变后必须同步native UV；populate仅补缺项，旧夹具保留旧坐标造成伪输入。
    t.pcurves.retain(|p| p.face_id != split.second_face);
    crate::exact_planar_pcurve::populate_planar_face_pcurves(
        t,
        split.second_face,
        new_frame.origin,
        new_frame.u_axis,
        new_frame.v_axis,
        1e-6,
    )
    .unwrap();
    for pcurve in t.pcurves.iter().filter(|p| p.face_id == split.second_face) {
        let edge = &t.edges[pcurve.edge_id.0];
        for (parameter, vertex) in [
            (edge.parameter_range.0, edge.start_vertex),
            (edge.parameter_range.1, edge.end_vertex),
        ] {
            let uv = pcurve.curve.evaluate(parameter).unwrap();
            assert!(
                (new_frame.evaluate(uv[0], uv[1]) - t.vertices[vertex.0].point).length() <= 1e-6
            );
        }
    }
    candidate.face_sources.push(vec![ExactBrepFaceSource {
        operand: BooleanOperandSide::Tool,
        face: FaceId(99),
    }]);
    candidate.retained.target_edges = (0..t.edges.len()).map(|i| (EdgeId(i), EdgeId(i))).collect();
    candidate.retained.target_loops = (0..t.loops.len())
        .map(|i| (rcmg_topo::LoopId(i), rcmg_topo::LoopId(i)))
        .collect();
    let result = super::super::finalize::with_planar_merge(candidate, 1e-6, true).unwrap();
    assert_eq!(result.topology.faces.len(), before.0);
    assert_eq!(result.topology.edges.len(), before.1);
    assert_eq!(result.retained.target_edges.len(), before.1);
    assert!(
        result
            .retained
            .target_edges
            .iter()
            .all(|(old, _)| *old != diagonal)
    );
    assert_eq!(result.retained.target_loops.len(), before.2 - 1);
    let joined = result
        .face_sources
        .iter()
        .find(|sources| sources.len() == 2)
        .unwrap();
    assert!(joined.contains(&ExactBrepFaceSource {
        operand: BooleanOperandSide::Target,
        face
    }));
    assert!(joined.contains(&ExactBrepFaceSource {
        operand: BooleanOperandSide::Tool,
        face: FaceId(99)
    }));
    assert!(result.audit.as_ref().unwrap().is_valid());
}
