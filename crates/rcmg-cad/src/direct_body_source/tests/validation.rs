//! 拓扑有引用不代表三维几何一致；开放/自交/非共面与错参数域分别拒绝。
use super::*;

#[test]
fn source_codec_rejects_open_topology_off_plane_vertex_and_inconsistent_supports() {
    let source = face(&[], &mut allocator());
    let mut open = source.clone();
    open.loops[0].edges.pop();
    let mut nonplanar = source.clone();
    nonplanar.vertices[0].position[0] += 1.0;
    let mut support = source.clone();
    support.edges[0].line_mut().unwrap().start[1] += 0.25;
    let mut parameter = source.clone();
    let DirectBodyPCurveGeometry::Line { origin, .. } = &mut parameter.pcurves[0].geometry else {
        panic!("旧fixture应为Line UV")
    };
    origin[1] += 0.25;
    let mut wrong_plane = source.clone();
    wrong_plane.faces[0].plane_mut().unwrap().origin[0] += 1.0;
    let mut degenerate = source.clone();
    degenerate.edges[0].degenerate = true;
    for bad in [open, nonplanar, support, parameter, wrong_plane, degenerate] {
        assert!(
            bad.to_brep().is_err(),
            "坏的几何/参数数据不能只靠拓扑引用通过"
        );
    }
}

#[test]
fn self_crossing_nonzero_area_contour_and_nonfinite_coordinates_fail_before_publish() {
    let self_crossing = vec![[0.0, 0.0], [4.0, 0.0], [0.0, 4.0], [4.0, 4.0], [1.0, -1.0]];
    let mut nonfinite = square();
    nonfinite[2][0] = f32::INFINITY;
    for outer in [self_crossing, nonfinite] {
        assert!(
            create_planar_face(
                PlanarFaceRequest {
                    plane: plane(),
                    outer: &outer,
                    holes: &[],
                    tolerance: 1.0e-5,
                },
                &mut allocator()
            )
            .is_err()
        );
    }
}

#[test]
fn exact_nonunit_plane_parameterization_roundtrips_without_silent_axis_normalization() {
    let mut source = face(&[], &mut allocator());
    source.faces[0].plane_mut().unwrap().u_axis = [0.0, 2.0, 0.0];
    for pcurve in &mut source.pcurves {
        let DirectBodyPCurveGeometry::Line { origin, direction } = &mut pcurve.geometry else {
            panic!("旧fixture应为Line UV")
        };
        origin[0] *= 0.5;
        direction[0] *= 0.5;
    }
    let decoded = source.to_brep().unwrap();
    let rcmg_topo::SurfaceGeometry::Plane(plane) = decoded.topology.faces[0].surface else {
        unreachable!()
    };
    assert_eq!(coordinates(plane.u_axis), [0.0, 2.0, 0.0]);
    let encoded =
        DirectBodySource::from_brep(&decoded.topology, source.tolerance, &mut allocator()).unwrap();
    assert_eq!(encoded.faces[0].plane(), source.faces[0].plane());
    assert_eq!(
        encoded
            .pcurves
            .iter()
            .map(|p| match p.geometry {
                DirectBodyPCurveGeometry::Line { direction, .. } => direction,
                _ => panic!("旧fixture应为Line UV"),
            })
            .collect::<Vec<_>>(),
        source
            .pcurves
            .iter()
            .map(|p| match p.geometry {
                DirectBodyPCurveGeometry::Line { direction, .. } => direction,
                _ => panic!("旧fixture应为Line UV"),
            })
            .collect::<Vec<_>>()
    );
}

#[test]
fn imprint_never_reuses_old_ids_when_allocator_rewinds_or_collides() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let ring = rectangle(&source, &source.faces[0].id, 0.25);
    let old = source.vertices[0].id.clone();
    assert!(matches!(
        imprint_solid_face(&source, &source.faces[0].id, &ring, &[], &mut || old
            .clone()),
        Err(DirectBodySourceError::InvalidStableId(_))
    ));
    assert_eq!(source.solids.len(), 1);
}

#[test]
fn top_level_open_shell_policy_rejects_empty_closed_or_duplicated_owners_and_stray_elements() {
    let source = face(&[], &mut allocator());
    let valid = source.to_brep().unwrap().topology;
    let roundtrip =
        DirectBodySource::from_brep(&valid, source.tolerance, &mut allocator()).unwrap();
    roundtrip.to_brep().unwrap();
    let mut empty = valid.clone();
    empty.shells[0].faces.clear();
    let mut closed = valid.clone();
    closed.shells[0].closed = true;
    let mut stray_vertex = valid.clone();
    stray_vertex.add_vertex(rcmg_core::XYZ::new(99.0, 99.0, 99.0));
    let mut stray_edge = valid.clone();
    stray_edge.add_edge(
        rcmg_topo::VertexId(0),
        rcmg_topo::VertexId(1),
        valid.edges[0].curve.clone(),
        valid.edges[0].parameter_range,
    );
    let mut stray_loop = valid.clone();
    let detached = stray_loop.add_loop(true);
    stray_loop.loops[detached.0].edges = valid.loops[0].edges.clone();
    let mut stray_face = valid.clone();
    let detached = stray_face.add_loop(true);
    stray_face.loops[detached.0].edges = valid.loops[0].edges.clone();
    stray_face.add_face(valid.faces[0].surface.clone(), detached);
    let mut duplicate_face = valid.clone();
    duplicate_face.shells[0].faces.push(rcmg_topo::FaceId(0));
    let mut duplicate_owner = valid.clone();
    let second = duplicate_owner.add_shell(false);
    duplicate_owner.shells[second.0]
        .faces
        .push(rcmg_topo::FaceId(0));
    for invalid in [
        empty,
        closed,
        stray_vertex,
        stray_edge,
        stray_loop,
        stray_face,
        duplicate_face,
        duplicate_owner,
    ] {
        assert!(
            DirectBodySource::from_brep(&invalid, source.tolerance, &mut allocator()).is_err(),
            "开放作者不能吞掉坏归属或低维孤立元素"
        );
    }
}
