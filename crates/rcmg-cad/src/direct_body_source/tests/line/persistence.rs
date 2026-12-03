//! 原Source serde往返和Undo/Redo所需字节/身份，不冒充真实App Writer验收。
use super::*;

#[test]
fn open_two_line_snapshot_roundtrips_and_continues_into_same_edge_closure() {
    let mut allocate = allocator();
    let (initial, face) = unit(&mut allocate);
    let ring = rectangle(&initial, &face, 0.25);
    let first = draw(&initial, &face, ring[0], ring[1], &mut allocate);
    let first_id = first.inserted_edges[0].clone();
    let second = draw(&first.source, &face, ring[1], ring[2], &mut allocate);
    let bytes = serde_json::to_vec(&second.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    reopened.to_brep().unwrap();
    assert_eq!(reopened, second.source);
    let third = draw(&reopened, &face, ring[2], ring[3], &mut allocate);
    let fourth = draw(&third.source, &face, ring[3], ring[0], &mut allocate);
    assert_eq!(
        fourth.source.edges.iter().find(|e| e.id == first_id),
        first.source.edges.iter().find(|e| e.id == first_id)
    );
    let pulled = pull_solid_face(
        &fourth.source,
        fourth.primary_face.as_deref().unwrap(),
        0.5,
        &mut allocate,
    )
    .unwrap();
    scalar_close(volume(&pulled.source), 1.125);
    assert_eq!(
        serde_json::to_vec(&second.source).unwrap(),
        bytes,
        "后续候选不改原存档/Undo源字节"
    );
}

#[test]
fn legacy_source_is_not_changed_by_read_or_failed_line_and_only_real_edit_publishes_native_v4() {
    let mut allocate = allocator();
    let (mut legacy, face) = unit(&mut allocate);
    legacy.version = LEGACY_DIRECT_BODY_SOURCE_VERSION;
    legacy.roots = None;
    let original = serde_json::to_vec(&legacy).unwrap();
    legacy.to_brep().unwrap();
    rejected(&legacy, &face);
    assert_eq!(serde_json::to_vec(&legacy).unwrap(), original);
    let first = draw(&legacy, &face, [0.2, 0.2], [0.8, 0.2], &mut allocate);
    assert_eq!(
        first.source.version,
        NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
    );
    assert!(first.source.plane_supports.is_some());
    assert!(first.source.roots.is_some());
    assert_eq!(serde_json::to_vec(&legacy).unwrap(), original);
    let undo: DirectBodySource = serde_json::from_slice(&original).unwrap();
    assert_eq!(undo, legacy);
}

fn rejected(source: &DirectBodySource, face: &str) {
    assert!(
        insert_planar_face_line(
            source,
            face,
            [0.2, 0.2],
            [0.2, 0.2],
            DirectBodyLineBudget::default(),
            &mut || panic!("失败不得分配ID")
        )
        .is_err()
    );
}
