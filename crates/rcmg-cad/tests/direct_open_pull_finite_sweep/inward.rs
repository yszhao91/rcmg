//! signed规范允许无障碍压凹；几何/材料/身份及真实碰撞分别守独立合同。
use super::*;
use rcmg_core::XYZ;
use std::collections::{BTreeMap, BTreeSet};

fn effective_normal(face: &DirectBodyFace) -> XYZ<f32> {
    let plane = face.plane().unwrap();
    let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
    xyz(plane.u_axis).cross(xyz(plane.v_axis)).normalize() * if face.reversed { -1. } else { 1. }
}

fn open_boundary(source: &DirectBodySource) -> BTreeSet<String> {
    let mut uses = BTreeMap::<String, Vec<bool>>::new();
    for face in &source.faces {
        for id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
            let ring = source.loops.iter().find(|ring| &ring.id == id).unwrap();
            for edge in &ring.edges {
                uses.entry(edge.edge_id.clone())
                    .or_default()
                    .push(edge.reversed != face.reversed);
            }
        }
    }
    assert!(
        uses.values()
            .all(|v| v.len() == 1 || (v.len() == 2 && v[0] != v[1]))
    );
    uses.into_iter()
        .filter_map(|(id, uses)| (uses.len() == 1).then_some(id))
        .collect()
}

#[test]
fn unobstructed_partition_inward_quarter_preserves_material_identity_and_upward_floor() {
    let (source, left_id, right_id) = partitioned();
    let before = source.clone();
    let mut allocated = 0;
    let edit = pull_open_shell_face(&source, &left_id, -0.25, &mut || {
        allocated += 1;
        format!("valid_recess_{allocated}")
    })
    .unwrap();
    assert!(allocated > 0);
    assert_eq!(source, before);
    assert_eq!(
        (
            edit.source.vertices.len(),
            edit.source.edges.len(),
            edit.source.faces.len()
        ),
        (16, 20, 7)
    );
    assert_eq!(edit.source.shells.len(), 1);
    assert_eq!(edit.source.shells[0].id, source.shells[0].id);
    assert!(!edit.source.shells[0].closed);
    assert!(edit.source.solids.is_empty());
    for old in &source.vertices {
        assert_eq!(
            edit.source.vertices.iter().find(|v| v.id == old.id),
            Some(old)
        );
        let next = edit
            .source
            .vertices
            .iter()
            .find(|v| v.id == old.id)
            .unwrap();
        assert_eq!(
            old.position.map(f32::to_bits),
            next.position.map(f32::to_bits)
        );
        assert_eq!(old.tolerance.to_bits(), next.tolerance.to_bits());
    }
    for old in &source.edges {
        assert_eq!(edit.source.edges.iter().find(|e| e.id == old.id), Some(old));
        let next = edit.source.edges.iter().find(|e| e.id == old.id).unwrap();
        assert_eq!(
            serde_json::to_vec(old).unwrap(),
            serde_json::to_vec(next).unwrap()
        );
    }
    for old in source.faces.iter().filter(|f| f.id != left_id) {
        assert_eq!(edit.source.faces.iter().find(|f| f.id == old.id), Some(old));
        for id in core::iter::once(&old.outer_loop).chain(&old.inner_loops) {
            let ring = source.loops.iter().find(|ring| &ring.id == id).unwrap();
            assert_eq!(
                edit.source.loops.iter().find(|next| next.id == ring.id),
                Some(ring)
            );
        }
    }
    assert!(edit.source.faces.iter().any(|face| face.id == right_id));
    let background = source
        .faces
        .iter()
        .find(|face| face.inner_loops.len() == 2)
        .unwrap();
    assert_eq!(
        edit.source
            .faces
            .iter()
            .find(|face| face.id == background.id),
        Some(background)
    );
    let decoded = edit.source.to_brep().unwrap();
    let primary = decoded.index[&edit.primary_face].index;
    let floor = &edit.source.faces[primary];
    assert_eq!(floor.plane().unwrap().origin[2], -0.25);
    assert_eq!(effective_normal(floor), XYZ::Z);
    let ring = &decoded.topology.loops[decoded.topology.faces[primary].outer_loop.0];
    for usage in &ring.edges {
        let edge = &decoded.topology.edges[usage.edge_id.0];
        for vertex in [edge.start_vertex, edge.end_vertex] {
            assert_eq!(decoded.topology.vertices[vertex.0].point.z, -0.25);
        }
    }
    let boundary = open_boundary(&source);
    assert_eq!(boundary.len(), 4);
    assert_eq!(open_boundary(&edit.source), boundary);
    // 手算：背景14+右片1+下压底1+四个(1×1/4)壁=17；开放壳不宣称实体体积。
    area(&edit.source, 17.);
    assert!(edit.evolution.modified.iter().any(|item| {
        item.source.kind == DirectBodyElementKind::Face
            && item.source.id == left_id
            && item.results.iter().any(|next| {
                next.kind == DirectBodyElementKind::Face && next.id == edit.primary_face
            })
    }));
    let bytes = serde_json::to_vec(&edit.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reopened, edit.source);
    reopened.to_brep().unwrap();
    assert_eq!(source, before);
}

#[test]
fn side_wall_sweep_crossing_the_opposite_wall_is_rejected_before_external_ids() {
    let (source, left_id, _) = partitioned();
    let raised = pull_open_shell_face(&source, &left_id, 1., &mut allocate("obstruction")).unwrap();
    let before = raised.source.clone();
    let find_wall = |x, sign| {
        let matches = raised
            .source
            .faces
            .iter()
            .filter(|face| face.plane().unwrap().origin[0] == x && effective_normal(face).x == sign)
            .collect::<Vec<_>>();
        assert_eq!(matches.len(), 1);
        matches[0]
    };
    let selected = find_wall(0.5, -1.);
    let obstacle = find_wall(1.5, 1.);
    assert_ne!(selected.id, obstacle.id);
    let decoded = raised.source.to_brep().unwrap();
    let opposing_area = measure_face_area(
        &decoded.topology,
        rcmg_topo::FaceId(decoded.index[&obstacle.id].index),
        ExactFaceAreaOptions::default(),
    )
    .unwrap();
    assert!((opposing_area - 1.).abs() < 1e-6);
    // 所选面有效法向-X；负拉2沿+X从x=.5扫到2.5，真实横穿对壁x=1.5。
    let mut allocated = 0;
    let error = pull_open_shell_face(&raised.source, &selected.id, -2., &mut || {
        allocated += 1;
        format!("forbidden_wall_cross_{allocated}")
    })
    .unwrap_err();
    assert!(
        matches!(error, DirectBodySourceError::OpenShellPullUnsupported(_)),
        "{error:?}"
    );
    assert_eq!(allocated, 0);
    assert_eq!(raised.source, before);
    raised.source.to_brep().unwrap();
}

#[test]
fn zero_and_nonfinite_open_shell_distances_do_not_allocate_or_modify_source() {
    let (source, selected, _) = partitioned();
    let before = source.clone();
    let mut allocated = 0;
    for distance in [0., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let error = pull_open_shell_face(&source, &selected, distance, &mut || {
            allocated += 1;
            format!("forbidden_distance_{allocated}")
        })
        .unwrap_err();
        assert!(matches!(error, DirectBodySourceError::InvalidDistance));
        assert_eq!(allocated, 0);
        assert_eq!(source, before);
    }
    source.to_brep().unwrap();
}
