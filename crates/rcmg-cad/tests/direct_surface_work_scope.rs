//! 混合根PushPull：独立面积/体积、原行身份及零发布负控。
#![cfg(feature = "std")]
use rcmg_cad::api::analysis::measurement::{
    ExactFaceAreaOptions, ExactMassPropertiesOptions, compute_exact_mass_properties,
    measure_face_area,
};
use rcmg_cad::api::kernel::topology::append_brep;
use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ExactTopologyEntity as E};
#[path = "direct_surface_work_scope/extra.rs"]
mod extra;

fn allocator(prefix: &str) -> impl FnMut() -> String + '_ {
    let mut next = 0;
    move || {
        next += 1;
        format!("{prefix}_{next}")
    }
}
fn face(x: f32) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [x, 0., 0.],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocator("face"),
    )
    .unwrap()
}
fn counts(s: &DirectBodySource) -> [usize; 7] {
    [
        s.vertices.len(),
        s.edges.len(),
        s.loops.len(),
        s.faces.len(),
        s.shells.len(),
        s.solids.len(),
        s.pcurves.len(),
    ]
}
fn fixture(solid: bool, second_shell: bool, shared_vertex: bool) -> (DirectBodySource, [usize; 7]) {
    let mut base = face(0.);
    if solid {
        base = extrude_open_face(&base, &base.faces[0].id, 1., &mut allocator("solid"))
            .unwrap()
            .source;
    }
    add_extras(base, second_shell, shared_vertex)
}

fn add_extras(
    base: DirectBodySource,
    second_shell: bool,
    shared_vertex: bool,
) -> (DirectBodySource, [usize; 7]) {
    let before = counts(&base);
    let decoded = base.to_brep().unwrap();
    let mut topology = decoded.topology;
    let mut roots = decoded.roots;
    if second_shell {
        let other = face(8.).to_brep().unwrap();
        let map = append_brep(&mut topology, &other.topology);
        roots.push(E::Shell(map.shells[0]));
    }
    let a = if shared_vertex {
        rcmg_topo::VertexId(0)
    } else {
        topology.add_vertex(XYZ::new(20., 0., 0.))
    };
    let b = topology.add_vertex(XYZ::new(21., 0., 0.));
    let edge = topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: topology.vertices[a.0].point,
            end: topology.vertices[b.0].point,
        },
        (0., 1.),
    );
    roots.push(E::Edge(edge));
    let point = topology.add_vertex(XYZ::new(30., 1., 0.));
    roots.push(E::Vertex(point));
    (
        DirectBodySource::from_brep_with_roots(
            &topology,
            base.tolerance,
            &roots,
            &mut allocator("seed"),
        )
        .unwrap(),
        before,
    )
}
fn preserved_tail(before: &DirectBodySource, after: &DirectBodySource, start: [usize; 7]) {
    let a = serde_json::to_value(before).unwrap();
    let b = serde_json::to_value(after).unwrap();
    for (table, skip) in [
        "vertices", "edges", "loops", "faces", "shells", "solids", "pcurves",
    ]
    .into_iter()
    .zip(start)
    {
        for row in a[table].as_array().unwrap().iter().skip(skip) {
            if table == "pcurves" {
                assert!(
                    b[table].as_array().unwrap().contains(row),
                    "未参与出现槽被改写:{row}"
                );
            } else {
                assert_eq!(
                    b[table]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|r| r["id"] == row["id"]),
                    Some(row),
                    "未参与行:{table}:{row}"
                );
            }
        }
    }
    for root in before.roots.as_ref().unwrap().iter().skip(1) {
        assert!(after.roots.as_ref().unwrap().contains(root));
    }
}

#[test]
fn face_and_solid_with_wire_and_point_use_original_public_modifiers_and_keep_tail_rows() {
    for solid in [false, true] {
        let (source, tail) = fixture(solid, false, false);
        let frozen = source.clone();
        let selected = source.faces[0].id.clone();
        if solid {
            // 原始盒为2×2×1；首Face是XZ侧面，外法向-Y，并非4面积顶面。
            assert_eq!(tail[0], 8);
            for x in [0., 2.] {
                for y in [0., 2.] {
                    for z in [0., 1.] {
                        assert!(
                            source.vertices[..tail[0]]
                                .iter()
                                .any(|v| v.position == [x, y, z])
                        );
                    }
                }
            }
            assert_eq!(
                source.faces[0].surface,
                DirectBodyFaceSurface::Plane(DirectBodyPlane {
                    origin: [0.; 3],
                    u_axis: [1., 0., 0.],
                    v_axis: [0., 0., 1.],
                })
            );
            assert!(!source.faces[0].reversed);
            let decoded = source.to_brep().unwrap();
            let area = measure_face_area(
                &decoded.topology,
                rcmg_topo::FaceId(0),
                ExactFaceAreaOptions::default(),
            )
            .unwrap();
            assert!((area - 2. * 1.).abs() < 1e-5);
        }
        let edit = if solid {
            pull_solid_face(&source, &selected, 0.25, &mut allocator("edit")).unwrap()
        } else {
            let r = extrude_open_face(&source, &selected, 0.25, &mut allocator("edit")).unwrap();
            DirectBodySolidEditResult {
                source: r.source,
                evolution: r.evolution,
                primary_faces: vec![r.primary_face],
            }
        };
        preserved_tail(&source, &edit.source, tail);
        assert_eq!(source, frozen);
        let decoded = edit.source.to_brep().unwrap();
        let owned = rcmg_topo::extract_exact_brep_from_roots(
            &decoded.topology,
            &[E::Solid(0)],
            rcmg_topo::exact_validation::ExactBRepRootPolicy::AllowClosedShellRoots,
            100000,
        )
        .unwrap();
        let mass =
            compute_exact_mass_properties(&owned.topology, ExactMassPropertiesOptions::default())
                .unwrap();
        assert!(
            (mass.volume
                - if solid {
                    2. * 2. * 1. + 2. * 1. * 0.25
                } else {
                    2. * 2. * 0.25
                })
            .abs()
                < 1e-5,
            "solid={solid}, mass={mass:?}, selected={:?}, points={:?}",
            source.faces[0],
            owned.topology.vertices
        );
        let json = serde_json::to_vec(&edit.source).unwrap();
        assert_eq!(
            serde_json::from_slice::<DirectBodySource>(&json).unwrap(),
            edit.source
        );
    }
}

#[test]
fn two_unrelated_shells_route_by_selected_root_and_preserve_the_other_shell() {
    let (source, tail) = fixture(false, true, false);
    let decoded = source.to_brep().unwrap();
    let face = rcmg_topo::FaceId(0);
    decoded
        .certify_surface_face_pull(face, source.tolerance)
        .unwrap();
    let edit =
        pull_direct_body_face(&source, &source.faces[0].id, 0.5, &mut allocator("auto")).unwrap();
    assert_eq!(edit.source.solids.len(), 1);
    assert_eq!(edit.source.shells.len(), 2);
    preserved_tail(&source, &edit.source, tail);
    let selected_other = source.faces[1].id.clone();
    let other =
        pull_direct_body_face(&source, &selected_other, 0.5, &mut allocator("other")).unwrap();
    assert!(other.source.faces.iter().any(|f| f == &source.faces[0]));
    assert_eq!(other.source.solids.len(), 1);
}

#[test]
fn boolean_shared_vertex_remains_explicit_atomic_gap_without_provenance() {
    let (source, _) = fixture(true, false, true);
    let frozen = source.clone();
    let mut allocations = 0;
    let error = pull_direct_body_face(&source, &source.faces[0].id, 1., &mut || {
        allocations += 1;
        format!("unexpected_{allocations}")
    })
    .unwrap_err();
    assert!(matches!(
        error,
        DirectBodySourceError::SurfaceWorkSharedTopology
    ));
    assert_eq!(allocations, 0);
    assert_eq!(source, frozen);
}

#[test]
fn mixed_invalid_distance_and_unknown_face_remain_zero_allocation_failures() {
    let (source, _) = fixture(false, false, false);
    let frozen = source.clone();
    for (id, d) in [(source.faces[0].id.as_str(), f32::NAN), ("missing", 1.)] {
        let mut calls = 0;
        assert!(
            pull_direct_body_face(&source, id, d, &mut || {
                calls += 1;
                format!("unexpected_{calls}")
            })
            .is_err()
        );
        assert_eq!(calls, 0);
        assert_eq!(source, frozen);
    }
}
