//! 同壳平面分区有向推拉的公共作者回归；不代替普通App物理输入验收。
#![cfg(feature = "std")]
#[path = "direct_open_pull_signed/continuation.rs"]
mod continuation;
#[path = "direct_open_pull_signed/fixture.rs"]
mod fixture;
use fixture::*;
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_topo::FaceId;

fn assert_step(distance: f32) {
    let (source, selected, neighbor) = partitioned();
    let before = source.clone();
    let old_neighbor = source.faces.iter().find(|f| f.id == neighbor).unwrap();
    let result = pull_open_shell_face(&source, &selected, distance, &mut allocate("step"))
        .unwrap_or_else(|error| panic!("signed={distance}: {error:?}"));
    assert_eq!(source, before, "原来源不能被候选修改");
    assert_eq!(
        result.source.version,
        NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
    );
    assert_eq!(result.source.shells.len(), 1);
    assert!(!result.source.shells[0].closed);
    assert!(result.source.solids.is_empty());
    assert_eq!(result.source.shells[0].id, source.shells[0].id);
    assert_eq!(
        (
            result.source.vertices.len(),
            result.source.edges.len(),
            result.source.faces.len()
        ),
        (10, 15, 6),
    );
    assert_eq!(
        result.source.faces.iter().find(|f| f.id == neighbor),
        Some(old_neighbor),
        "原邻面及其原生参数架保持原行",
    );
    for old in &source.vertices {
        assert_eq!(
            result.source.vertices.iter().find(|v| v.id == old.id),
            Some(old)
        );
    }
    for old in &source.edges {
        assert_eq!(
            result.source.edges.iter().find(|e| e.id == old.id),
            Some(old)
        );
    }
    for id in core::iter::once(&old_neighbor.outer_loop).chain(&old_neighbor.inner_loops) {
        let old = source.loops.iter().find(|item| &item.id == id).unwrap();
        assert_eq!(
            result.source.loops.iter().find(|item| &item.id == id),
            Some(old)
        );
    }
    let decoded = result.source.to_brep().unwrap();
    let primary = FaceId(decoded.index[&result.primary_face].index);
    let cap = &result.source.faces[primary.0];
    let plane = cap.plane().unwrap();
    let u = XYZ::new(plane.u_axis[0], plane.u_axis[1], plane.u_axis[2]);
    let v = XYZ::new(plane.v_axis[0], plane.v_axis[1], plane.v_axis[2]);
    let effective = u.cross(v).normalize() * if cap.reversed { -1. } else { 1. };
    assert_eq!([effective.x, effective.y, effective.z], [0., 0., 1.]);
    let ring = &decoded.topology.loops[decoded.topology.faces[primary.0].outer_loop.0];
    for usage in &ring.edges {
        let edge = &decoded.topology.edges[usage.edge_id.0];
        for at in [edge.start_vertex, edge.end_vertex] {
            assert_eq!(decoded.topology.vertices[at.0].point.z, distance);
        }
    }
    let cap_area =
        measure_face_area(&decoded.topology, primary, ExactFaceAreaOptions::default()).unwrap();
    assert!((cap_area - 1.).abs() < 1e-6);
    let area = decoded
        .topology
        .faces
        .iter()
        .map(|face| {
            measure_face_area(&decoded.topology, face.id, ExactFaceAreaOptions::default()).unwrap()
        })
        .sum::<f64>();
    // 两个单位面保面积2，目标四条单位边沿|d|生成四壁：2+4*|d|。
    assert!(
        (area - (2. + 4. * f64::from(distance.abs()))).abs() < 1e-6,
        "area={area}"
    );
    assert!(result.evolution.modified.iter().any(|item| {
        item.source.kind == DirectBodyElementKind::Face
            && item.source.id == selected
            && item.results.iter().any(|next| {
                next.kind == DirectBodyElementKind::Face && next.id == result.primary_face
            })
    }));
    let bytes = serde_json::to_vec(&result.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reopened, result.source);
    reopened.to_brep().unwrap();
    assert_eq!(source, before);
}

#[test]
fn adjacent_open_quads_outward_control_preserves_the_original_shared_edge() {
    assert_step(0.25);
}

#[test]
fn adjacent_open_quads_inward_quarter_forms_a_recess_with_original_neighbor_and_upward_cap() {
    // 正负向共用原来源和完整扫掠认证，不能仅因负号直接拒绝。
    assert_step(-0.25);
}

#[test]
fn inward_sweep_crossing_an_existing_same_shell_floor_is_rejected_before_persistent_ids() {
    let (source, selected) = obstructed();
    let before = source.clone();
    let decoded = source.to_brep().unwrap();
    let target = FaceId(decoded.index[&selected].index);
    // 同一壳的下方单位板位于本笔内部z=-1/8；位移-1/4会横穿其正面积。
    // 原正法向全壳支撑测试能通过，不能被误当作负向扫掠的无碰撞证书。
    certify_open_shell_face_pull(&decoded.topology, target, source.tolerance).unwrap();
    let floor = decoded
        .topology
        .faces
        .iter()
        .find(|face| {
            let ring = &decoded.topology.loops[face.outer_loop.0];
            ring.edges.iter().all(|usage| {
                let edge = &decoded.topology.edges[usage.edge_id.0];
                [edge.start_vertex, edge.end_vertex]
                    .iter()
                    .all(|id| decoded.topology.vertices[id.0].point.z == -0.125)
            })
        })
        .unwrap();
    assert_ne!(floor.id, target);
    let floor_area = measure_face_area(&decoded.topology, floor.id, Default::default()).unwrap();
    assert!((floor_area - 1.).abs() < 1e-6);
    let mut calls = 0;
    let error = pull_open_shell_face(&source, &selected, -0.25, &mut || {
        calls += 1;
        format!("forbidden_collision_{calls}")
    })
    .unwrap_err();
    assert!(
        matches!(error, DirectBodySourceError::OpenShellPullUnsupported(_)),
        "{error:?}"
    );
    assert_eq!(calls, 0);
    assert_eq!(source, before);
    let reader: DirectBodySource =
        serde_json::from_slice(&serde_json::to_vec(&source).unwrap()).unwrap();
    assert_eq!(reader, source);
    reader.to_brep().unwrap();
}
