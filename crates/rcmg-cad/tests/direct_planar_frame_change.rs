//! 几何共面不同native框的公开作者RED规格；不是已实现/OS或GPU验收。
#![cfg(feature = "std")]
#[path = "direct_planar_frame_change/fixture.rs"]
mod fixture;
#[path = "direct_planar_frame_change/negative.rs"]
mod negative;
#[path = "direct_planar_frame_change/outside.rs"]
mod outside;
use fixture::*;
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::*;
use std::collections::BTreeSet;

fn reopen(source: &DirectBodySource) -> DirectBodySource {
    let read: DirectBodySource =
        serde_json::from_slice(&serde_json::to_vec(source).unwrap()).unwrap();
    assert_eq!(&read, source);
    read.to_brep().unwrap();
    read
}
fn area(source: &DirectBodySource, expected: f64) {
    let decoded = source.to_brep().unwrap();
    let actual = decoded
        .topology
        .faces
        .iter()
        .map(|face| {
            measure_face_area(&decoded.topology, face.id, ExactFaceAreaOptions::default()).unwrap()
        })
        .sum::<f64>();
    assert!(
        (actual - expected).abs() <= 20. * f64::from(source.tolerance),
        "area={actual} expected={expected}"
    );
}
fn preserve_remote(source: &DirectBodySource, next: &DirectBodySource, id: &str) {
    let old = source.faces.iter().find(|f| f.id == id).unwrap();
    assert_eq!(next.faces.iter().find(|f| f.id == id), Some(old));
    for ring in core::iter::once(&old.outer_loop).chain(&old.inner_loops) {
        let old = source.loops.iter().find(|l| &l.id == ring).unwrap();
        assert_eq!(next.loops.iter().find(|l| &l.id == ring), Some(old));
    }
    let old = source
        .pcurves
        .iter()
        .filter(|p| p.face_id == id)
        .collect::<Vec<_>>();
    let new = next
        .pcurves
        .iter()
        .filter(|p| p.face_id == id)
        .collect::<Vec<_>>();
    assert_eq!(old.len(), new.len());
    assert!(old.iter().all(|row| new.contains(row)));
}

#[test]
fn translated_rotated_scaled_sheared_and_mirrored_native_frames_share_one_readonly_scope() {
    for case in cases() {
        let f = fixture(&case);
        let before = f.source.clone();
        let scope = f
            .source
            .planar_face_line_scope(&f.left, Default::default())
            .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        assert_eq!(scope.plane, case.base);
        assert_eq!(
            (scope.faces.len(), scope.edges.len(), scope.vertices.len()),
            (3, 11, 10)
        );
        assert_eq!(
            scope.faces.into_iter().collect::<BTreeSet<_>>(),
            f.source.faces.iter().map(|row| row.id.clone()).collect()
        );
        for vertex in scope.vertices {
            let original = f
                .source
                .vertices
                .iter()
                .find(|row| row.id == vertex.vertex_id)
                .unwrap();
            assert_eq!(
                original.position.map(f32::to_bits),
                vertex.source_point.map(f32::to_bits)
            );
        }
        assert_eq!(f.source, before);
        area(&f.source, 3. * case.area_scale);
    }
}

#[test]
fn line_crosses_real_frame_seam_and_preserves_remote_surface_pcurve_ids_and_native_source() {
    for case in cases() {
        let f = fixture(&case);
        let before = f.source.clone();
        let result = insert_planar_face_line(
            &f.source,
            &f.left,
            [-0.5, 0.5],
            [2.5, 0.5],
            Default::default(),
            &mut allocate("cross_frames"),
        )
        .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        let DirectBodyLineEditResult::Changed(change) = result else {
            panic!()
        };
        let read = reopen(&change.source);
        assert_eq!(
            (read.vertices.len(), read.edges.len(), read.faces.len()),
            (17, 19, 5)
        );
        assert_eq!(read.version, NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION);
        for old in &f.source.vertices {
            assert_eq!(read.vertices.iter().find(|row| row.id == old.id), Some(old));
        }
        // 独立fixture已有三条穿越边；真实TX仅允许这些原边换代，其余原曲线/trim不改。
        let pair = |edge: &DirectBodyEdge| {
            [edge.start_vertex.as_str(), edge.end_vertex.as_str()].map(|id| {
                f.source
                    .vertices
                    .iter()
                    .find(|row| row.id == id)
                    .unwrap()
                    .position
                    .map(f32::to_bits)
            })
        };
        let cut = f
            .source
            .edges
            .iter()
            .filter(|edge| {
                let endpoints = pair(edge);
                (0..=2).any(|x| {
                    let a = world(case.base, [x as f32, 0.]).map(f32::to_bits);
                    let b = world(case.base, [x as f32, 1.]).map(f32::to_bits);
                    endpoints == [a, b] || endpoints == [b, a]
                })
            })
            .map(|row| row.id.as_str())
            .collect::<BTreeSet<_>>();
        assert_eq!(cut.len(), 3);
        for old in f
            .source
            .edges
            .iter()
            .filter(|row| !cut.contains(row.id.as_str()))
        {
            assert_eq!(read.edges.iter().find(|row| row.id == old.id), Some(old));
        }
        preserve_remote(&f.source, &read, &f.remote);
        for row in f.source.plane_supports.iter().flatten() {
            assert!(read.plane_supports.as_ref().unwrap().contains(row));
        }
        for row in f.source.planar_vertex_parameters.iter().flatten() {
            assert!(
                read.planar_vertex_parameters
                    .as_ref()
                    .unwrap()
                    .contains(row)
            );
        }
        for row in f.source.planar_edge_parameters.iter().flatten() {
            assert!(read.planar_edge_parameters.as_ref().unwrap().contains(row));
        }
        area(&read, 3. * case.area_scale);
        let continuation = insert_planar_root_line(
            &read,
            DirectBodyRootLineRequest {
                plane: case.base,
                start: [2.5, 0.5],
                end: [3., 0.5],
                endpoint_vertices: [Some(&change.endpoint_vertices[1]), None],
            },
            Default::default(),
            &mut allocate("continue_frame_change"),
        )
        .unwrap();
        let DirectBodyLineEditResult::Changed(continuation) = continuation else {
            panic!()
        };
        assert_eq!(
            continuation.endpoint_vertices[0],
            change.endpoint_vertices[1]
        );
        let final_read = reopen(&continuation.source);
        assert_eq!(
            (
                final_read.vertices.len(),
                final_read.edges.len(),
                final_read.faces.len()
            ),
            (18, 20, 5)
        );
        preserve_remote(&f.source, &final_read, &f.remote);
        area(&final_read, 3. * case.area_scale);
        assert_eq!(f.source, before);
    }
}
