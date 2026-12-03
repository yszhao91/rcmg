//! 两绕向/Codec版本与实际Arc、非共面来源的完整拒绝合同。
use super::*;
use rcmg_cad::api::modeling::direct::{
    DirectBodyEdgeGeometry, PlanarCircleRequest, create_planar_circle, erase_body_edges,
};

fn empty_v3() -> DirectBodySource {
    let mut calls = 0;
    let source =
        DirectBodySource::from_analytic_brep(&rcmg_topo::BRepTopology::new(), 1e-5, &mut || {
            calls += 1;
            format!("empty_must_not_allocate_{calls}")
        })
        .unwrap();
    assert_eq!(calls, 0);
    assert_eq!(source.version, 3);
    assert_eq!(source.analytic_curves.as_deref(), Some([].as_slice()));
    assert_eq!(source.roots.as_deref(), Some([].as_slice()));
    source.to_brep().unwrap();
    source
}

#[test]
fn root_rectangle_both_windings_upgrade_real_legacy_edits_and_preserve_all_previous_edges() {
    for seed in [empty(), empty_v3()] {
        for reverse in [false, true] {
            let mut source = seed.clone();
            let mut points = [[0., 0.], [2., 0.], [2., 1.], [0., 1.], [0., 0.]];
            if reverse {
                points.reverse();
            }
            let mut serial = 0;
            for (at, pair) in points.windows(2).enumerate() {
                let change = draw(&source, pair[0], pair[1], &mut serial);
                assert_eq!(
                    change.source.version,
                    rcmg_cad::api::modeling::direct::NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
                );
                assert!(change.source.plane_supports.is_some());
                if seed.version == 3 {
                    assert_eq!(
                        change.source.analytic_curves.as_deref(),
                        Some([].as_slice())
                    );
                }
                if at == 0 {
                    assert_eq!(
                        (change.source.vertices.len(), change.source.edges.len()),
                        (2, 1)
                    );
                    assert!(change.source.faces.is_empty() && change.source.loops.is_empty());
                }
                source = change.source;
            }
            let decoded = source.to_brep().unwrap();
            assert_eq!(
                (
                    source.vertices.len(),
                    source.edges.len(),
                    source.faces.len()
                ),
                (4, 4, 1)
            );
            assert_eq!(source.pcurves.len(), 4);
            assert_eq!(
                measure_face_area(
                    &decoded.topology,
                    rcmg_topo::FaceId(0),
                    ExactFaceAreaOptions::default()
                )
                .unwrap(),
                2.
            );
        }
    }
}

fn actual_arc_root() -> DirectBodySource {
    let mut serial = 0;
    let mut allocate = || {
        serial += 1;
        format!("arc_root_seed_{serial}")
    };
    let circle = create_planar_circle(
        PlanarCircleRequest {
            plane: xy(),
            center: [0., 0.],
            radius: 1.,
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let removed = circle
        .edges
        .iter()
        .take(3)
        .map(|edge| edge.id.as_str())
        .collect::<Vec<_>>();
    let source = erase_body_edges(&circle, &removed, Default::default(), &mut allocate)
        .unwrap()
        .source;
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (2, 1, 0)
    );
    assert!(matches!(
        source.edges[0].geometry,
        DirectBodyEdgeGeometry::CircularArc { .. }
    ));
    source.to_brep().unwrap();
    source
}

fn offplane_line_root() -> DirectBodySource {
    let mut source = loose();
    for vertex in &mut source.vertices {
        vertex.position[2] = 1.;
    }
    let DirectBodyEdgeGeometry::Line(line) = &mut source.edges[0].geometry else {
        panic!()
    };
    line.start[2] = 1.;
    line.end[2] = 1.;
    source.to_brep().unwrap();
    source
}

#[test]
fn related_arc_stays_typed_rejected_while_an_unrelated_plane_line_is_preserved() {
    let source = actual_arc_root();
    let snapshot = source.clone();
    assert!(matches!(
        source.check_planar_root_line_context(xy(), Default::default()),
        Err(DirectBodyLineError::UnsupportedSource)
    ));
    let mut calls = 0;
    let error = insert(
        &source,
        xy(),
        [-1., 0.],
        [1., 0.],
        Default::default(),
        &mut || {
            calls += 1;
            format!("unsupported_root_{calls}")
        },
    )
    .unwrap_err();
    assert!(matches!(error, DirectBodyLineError::UnsupportedSource));
    assert_eq!(calls, 0);
    assert_eq!(source, snapshot);
    let other = offplane_line_root();
    let snapshot = other.clone();
    other
        .check_planar_root_line_context(xy(), Default::default())
        .unwrap();
    let mut serial = 0;
    let result = insert(
        &other,
        xy(),
        [-1., 0.],
        [1., 0.],
        Default::default(),
        &mut || {
            serial += 1;
            format!("new_xy_{serial}")
        },
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("新Plane真实一笔必须Changed")
    };
    change.source.to_brep().unwrap();
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (4, 2, 0)
    );
    for vertex in &other.vertices {
        assert_eq!(
            change.source.vertices.iter().find(|v| v.id == vertex.id),
            Some(vertex)
        );
    }
    for edge in &other.edges {
        assert_eq!(
            change.source.edges.iter().find(|e| e.id == edge.id),
            Some(edge)
        );
    }
    let scope = change
        .source
        .planar_root_line_scope(xy(), Default::default())
        .unwrap();
    assert_eq!(
        scope
            .edges
            .iter()
            .map(|edge| &edge.edge_id)
            .collect::<Vec<_>>(),
        change.inserted_edges.iter().collect::<Vec<_>>()
    );
    assert_eq!(scope.vertices.len(), 2);
    assert_eq!(other, snapshot);
}
