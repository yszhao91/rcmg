//! 开放平面同源连续分面：解析面积Oracle及未支持局部拉伸的显式拒绝。
use super::*;

fn area(source: &DirectBodySource) -> f64 {
    let body = source.to_brep().unwrap();
    body.topology
        .faces
        .iter()
        .map(|face| {
            crate::exact_face_area::measure_face_area(
                &body.topology,
                face.id,
                crate::exact_face_area::ExactFaceAreaOptions::default(),
            )
            .unwrap()
        })
        .sum()
}

#[test]
fn open_plane_can_be_imprinted_again_without_losing_other_faces_or_stable_identity() {
    let mut allocate = allocator();
    let source = face(&[], &mut allocate);
    let frozen = source.clone();
    let ring = rectangle(&source, &source.faces[0].id, 0.25);
    let first =
        imprint_planar_face(&source, &source.faces[0].id, &ring, &[], &mut allocate).unwrap();
    assert!(first.source.solids.is_empty());
    assert_eq!(first.source.shells.len(), 1);
    assert!(!first.source.shells[0].closed);
    assert_eq!(first.source.shells[0].id, source.shells[0].id);
    assert_eq!(first.source.faces.len(), 2);
    assert_eq!(
        first.source.vertices[..source.vertices.len()],
        source.vertices
    );
    assert!(
        !first
            .source
            .faces
            .iter()
            .any(|face| face.id == source.faces[0].id)
    );
    near(area(&first.source), 16.0);
    let outside = first
        .source
        .faces
        .iter()
        .find(|face| face.id != first.primary_face)
        .unwrap();
    let next_ring = rectangle(&first.source, &first.primary_face, 0.25);
    let second = imprint_planar_face(
        &first.source,
        &first.primary_face,
        &next_ring,
        &[],
        &mut allocate,
    )
    .unwrap();
    assert_eq!(second.source.faces.len(), 3);
    assert!(second.source.faces.iter().any(|face| face.id == outside.id));
    assert!(
        !second
            .source
            .faces
            .iter()
            .any(|face| face.id == first.primary_face)
    );
    near(area(&second.source), 16.0);
    let DirectBodyReferenceResolution::Ambiguous(results) =
        second.evolution.resolve(&DirectBodyElementRef {
            kind: DirectBodyElementKind::Face,
            id: first.primary_face.clone(),
        })
    else {
        panic!("连续分面不能让旧引用静默指向外侧面")
    };
    assert_eq!(results.len(), 2);
    #[cfg(feature = "std")]
    {
        let json = serde_json::to_string(&second.source).unwrap();
        let reopened: DirectBodySource = serde_json::from_str(&json).unwrap();
        assert_eq!(reopened, second.source);
        near(area(&reopened), 16.0);
    }
    assert_eq!(source, frozen);
}

#[test]
fn open_plane_existing_holes_are_reassigned_and_new_hole_patches_preserve_area() {
    let mut allocate = allocator();
    let source = face(&[hole()], &mut allocate);
    let ring = rectangle(&source, &source.faces[0].id, 0.125);
    let imprinted =
        imprint_planar_face(&source, &source.faces[0].id, &ring, &[], &mut allocate).unwrap();
    assert_eq!(imprinted.source.faces.len(), 2);
    assert!(imprinted.source.solids.is_empty());
    let inside = imprinted
        .source
        .faces
        .iter()
        .find(|face| face.id == imprinted.primary_face)
        .unwrap();
    assert_eq!(inside.inner_loops, source.faces[0].inner_loops);
    near(area(&imprinted.source), 12.0);

    let plain = face(&[], &mut allocate);
    let outer = rectangle(&plain, &plain.faces[0].id, 0.125);
    let hole = rectangle(&plain, &plain.faces[0].id, 0.375);
    let annulus =
        imprint_planar_face(&plain, &plain.faces[0].id, &outer, &[hole], &mut allocate).unwrap();
    assert_eq!(annulus.source.faces.len(), 3);
    assert_eq!(annulus.source.shells[0].faces.len(), 3);
    near(area(&annulus.source), 16.0);
    assert_eq!(
        annulus
            .source
            .faces
            .iter()
            .find(|face| face.id == annulus.primary_face)
            .unwrap()
            .inner_loops
            .len(),
        1
    );
}

#[test]
fn partial_extrude_of_split_open_shell_is_explicitly_rejected_without_discarding_remaining_faces() {
    let mut allocate = allocator();
    let source = face(&[], &mut allocate);
    let ring = rectangle(&source, &source.faces[0].id, 0.25);
    let split =
        imprint_planar_face(&source, &source.faces[0].id, &ring, &[], &mut allocate).unwrap();
    let frozen = split.source.clone();
    for distance in [-1.0, 1.0] {
        assert!(matches!(
            extrude_open_face(&split.source, &split.primary_face, distance, &mut allocate),
            Err(DirectBodySourceError::NotSingleOpenFace)
        ));
        assert_eq!(split.source, frozen);
    }
    let outer = rectangle(&split.source, &split.primary_face, 0.0);
    assert!(
        imprint_planar_face(
            &split.source,
            &split.primary_face,
            &outer,
            &[],
            &mut allocate
        )
        .is_err()
    );
    assert_eq!(split.source, frozen);
    near(area(&split.source), 16.0);
}
