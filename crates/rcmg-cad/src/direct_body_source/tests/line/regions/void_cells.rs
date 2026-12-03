//! 新小闭圈真实成面，但不授权复活旧void外侧annulus；期望面积独立解析给定。
use super::*;

#[test]
fn a_new_closed_cell_inside_an_existing_face_hole_preserves_the_void_annulus_and_old_material() {
    let mut allocate = allocator();
    let holes = vec![vec![[-1., -1.], [-1., 1.], [1., 1.], [1., -1.]]];
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: xy(),
            outer: &[[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
            holes: &holes,
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let original_face = source.faces[0].clone();
    let original_shell = source.shells[0].clone();
    let original_pcurves = source.pcurves.clone();
    let original_edges = source.edges.clone();
    let next = ring(
        source.clone(),
        [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]],
        &mut allocate,
    );
    next.to_brep().unwrap();
    assert_eq!((next.faces.len(), next.shells.len()), (2, 2));
    assert_eq!(
        next.faces.iter().find(|f| f.id == original_face.id),
        Some(&original_face)
    );
    assert_eq!(
        next.shells.iter().find(|s| s.id == original_shell.id),
        Some(&original_shell)
    );
    assert_eq!(
        next.pcurves
            .iter()
            .filter(|p| p.face_id == original_face.id)
            .cloned()
            .collect::<Vec<_>>(),
        original_pcurves
    );
    for edge in &original_edges {
        assert_eq!(next.edges.iter().find(|e| e.id == edge.id), Some(edge));
    }
    scalar_close(area(&next, &original_face.id), 12.);
    let inner = next
        .faces
        .iter()
        .find(|f| f.id != original_face.id)
        .unwrap();
    assert!(inner.inner_loops.is_empty());
    scalar_close(area(&next, &inner.id), 1.);
    scalar_close(total_area(&next), 13.);
    assert_eq!(source.faces, vec![original_face]);
}

#[test]
fn a_new_small_loop_inside_an_old_void_wire_does_not_revive_the_larger_old_cell() {
    let mut allocate = allocator();
    let source = wire_square(&mut allocate);
    let original_edges = source.edges.clone();
    let next = ring(
        source.clone(),
        [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]],
        &mut allocate,
    );
    next.to_brep().unwrap();
    assert_eq!((next.faces.len(), next.shells.len()), (1, 1));
    assert!(next.faces[0].inner_loops.is_empty());
    scalar_close(total_area(&next), 4.);
    for edge in &original_edges {
        assert_eq!(next.edges.iter().find(|e| e.id == edge.id), Some(edge));
        assert!(
            next.roots
                .as_ref()
                .unwrap()
                .contains(&DirectBodyElementRef {
                    kind: DirectBodyElementKind::Edge,
                    id: edge.id.clone(),
                })
        );
    }
    // 继续在新material内嵌套仍得到两面，总面积保持4，而不是填满旧16单位void。
    let nested = ring(
        next,
        [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]],
        &mut allocate,
    );
    nested.to_brep().unwrap();
    assert_eq!(nested.faces.len(), 2);
    scalar_close(total_area(&nested), 4.);
    for edge in &original_edges {
        assert_eq!(nested.edges.iter().find(|e| e.id == edge.id), Some(edge));
    }
    assert!(source.faces.is_empty());
}
