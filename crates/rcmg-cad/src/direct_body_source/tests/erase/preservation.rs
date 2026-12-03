//! 保留原生裁剪参数/真实孔洞与批失败；不把旧ID变成新几何。
use super::*;
#[test]
fn native_trim_unselected_edge_stays_byte_equivalent_after_heal_and_redraw() {
    let mut allocate = allocator();
    let (base, face) = unit(&mut allocate);
    let first = draw(&base, &face, RING[0], RING[1], &mut allocate);
    let mut source = first.source;
    let id = first.inserted_edges[0].clone();
    super::super::line::reparameterize_line_two_to_four(&mut source, &id);
    let mut to_erase = String::new();
    for at in 1..4 {
        let change = draw(&source, &face, RING[at], RING[(at + 1) % 4], &mut allocate);
        if at == 1 {
            to_erase = change.inserted_edges[0].clone();
        }
        source = change.source;
    }
    let native = source.edges.iter().find(|e| e.id == id).unwrap().clone();
    let healed =
        erase_body_edges(&source, &[&to_erase], Default::default(), &mut allocate).unwrap();
    assert_eq!(
        healed.source.edges.iter().find(|e| e.id == id),
        Some(&native)
    );
    let closed = draw(
        &healed.source,
        healed.primary_face.as_ref().unwrap(),
        RING[1],
        RING[2],
        &mut allocate,
    );
    assert_eq!(
        closed.source.edges.iter().find(|e| e.id == id),
        Some(&native)
    );
    near(volume(&closed.source), 1.);
}

#[test]
fn erase_real_hole_boundary_is_not_untrim_and_invalid_later_target_is_atomic() {
    let mut allocate = allocator();
    let source = super::super::face(&[hole()], &mut allocate);
    let before = source.clone();
    let inner = &source.loops.iter().find(|l| !l.is_outer).unwrap().edges[0].edge_id;
    let erased = erase_body_edges(&source, &[inner], Default::default(), &mut || {
        panic!("孔边界删除使面失效，不填孔也不造新身份")
    })
    .unwrap();
    assert!(erased.source.faces.is_empty());
    assert_eq!(erased.source.edges.len(), source.edges.len() - 1);
    assert!(erased.source.loops.is_empty());
    erased.source.to_brep().unwrap();
    assert!(matches!(
        erase_body_edges(
            &source,
            &[&source.edges[0].id, "missing-edge"],
            Default::default(),
            &mut || panic!("后项坏引用不能部分执行")
        ),
        Err(DirectBodyEraseError::Source(_))
    ));
    assert_eq!(source, before);
}

#[test]
fn batch_loose_erase_retains_surface_ids_and_returns_no_fake_face_or_pure_line_author() {
    let mut allocate = allocator();
    let (base, face) = unit(&mut allocate);
    let a = draw(&base, &face, RING[0], RING[1], &mut allocate);
    let b = draw(&a.source, &face, RING[1], RING[2], &mut allocate);
    let result = erase_body_edges(
        &b.source,
        &[&a.inserted_edges[0], &b.inserted_edges[0]],
        Default::default(),
        &mut || panic!("散边批删不生成ID"),
    )
    .unwrap();
    assert!(result.primary_face.is_none());
    assert_eq!(result.source.faces, base.faces);
    assert_eq!(result.source.loops, base.loops);
    assert_eq!(result.source.edges, base.edges);
    assert_eq!(result.source.vertices, base.vertices);
    assert_eq!(result.source.roots.as_ref().unwrap().len(), 1);
    near(volume(&result.source), 1.);
}
