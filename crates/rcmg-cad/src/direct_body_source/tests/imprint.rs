//! 原物体面分割仍是一个闭体，体积、旧ID和孔环归属有独立Oracle。
use super::*;

#[test]
fn imprint_rectangle_on_each_of_six_faces_preserves_solid_volume_and_untouched_ids() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let frozen = source.clone();
    assert_eq!(source.faces.len(), 6);
    near(volume(&source), 96.0);
    for face in &source.faces {
        let ring = rectangle(&source, &face.id, 0.25);
        let result = imprint_solid_face(&source, &face.id, &ring, &[], &mut allocate).unwrap();
        assert_eq!(result.source.solids.len(), 1);
        assert_eq!(result.source.shells.len(), 1);
        assert_eq!(result.source.faces.len(), 7);
        near(volume(&result.source), 96.0);
        assert!(
            result
                .source
                .faces
                .iter()
                .any(|face| face.id == result.primary_face)
        );
        assert_eq!(
            result.source.vertices[..source.vertices.len()],
            source.vertices
        );
        assert_eq!(result.source.edges[..source.edges.len()], source.edges);
        assert_eq!(result.source.solids[0].id, source.solids[0].id);
        let reference = DirectBodyElementRef {
            kind: DirectBodyElementKind::Face,
            id: face.id.clone(),
        };
        let DirectBodyReferenceResolution::Ambiguous(results) =
            result.evolution.resolve(&reference)
        else {
            panic!("原面已明确分成内外两面")
        };
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|item| item.id != face.id));
        assert!(results.iter().any(|item| item.id == result.primary_face));
        assert!(
            !result.source.faces.iter().any(|item| item.id == face.id),
            "旧分裂面必须退休，不能靠保留槽位隐式选外侧面"
        );
        for old in source.faces.iter().filter(|item| item.id != face.id) {
            assert!(result.source.faces.iter().any(|item| item.id == old.id));
        }
    }
    assert_eq!(source, frozen);
}

#[test]
fn imprint_region_with_hole_retains_hole_patch_and_original_material() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let face = source
        .faces
        .iter()
        .find(|face| normal(face).x > 0.9)
        .unwrap();
    let outer = rectangle(&source, &face.id, 0.125);
    let hole = rectangle(&source, &face.id, 0.375);
    let result = imprint_solid_face(&source, &face.id, &outer, &[hole], &mut allocate).unwrap();
    assert_eq!(result.source.solids.len(), 1);
    assert_eq!(result.source.faces.len(), 8);
    let patch = result
        .source
        .faces
        .iter()
        .find(|face| face.id == result.primary_face)
        .unwrap();
    assert_eq!(patch.inner_loops.len(), 1);
    near(volume(&result.source), 96.0);
    let DirectBodyReferenceResolution::Ambiguous(results) =
        result.evolution.resolve(&DirectBodyElementRef {
            kind: DirectBodyElementKind::Face,
            id: face.id.clone(),
        })
    else {
        panic!("原面分成外侧、带孔patch和孔内patch")
    };
    assert_eq!(results.len(), 3);
}

#[test]
fn nonclosed_outside_touching_and_crossing_contours_do_not_change_the_source() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let frozen = source.clone();
    let face = &source.faces[0];
    let valid = rectangle(&source, &face.id, 0.25);
    let mut crossing = valid.clone();
    crossing[1][0] += 100.0;
    let mut closed_twice = valid.clone();
    closed_twice.push(closed_twice[0]);
    for ring in [
        vec![],
        vec![valid[0], valid[1]],
        rectangle(&source, &face.id, 0.0),
        rectangle(&source, &face.id, -0.25),
        crossing,
        closed_twice,
    ] {
        assert!(imprint_solid_face(&source, &face.id, &ring, &[], &mut allocate).is_err());
        assert_eq!(source, frozen);
    }
    assert!(matches!(
        imprint_solid_face(&source, "missing", &valid, &[], &mut allocate),
        Err(DirectBodySourceError::MissingReference(_))
    ));
    let open = super::face(&[], &mut allocate);
    assert!(matches!(
        imprint_solid_face(&open, &open.faces[0].id, &valid, &[], &mut allocate),
        Err(DirectBodySourceError::NotSingleSolid)
    ));
}
