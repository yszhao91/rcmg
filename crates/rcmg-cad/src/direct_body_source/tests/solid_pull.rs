//! 正拉/负凹实际修改同一个实体，不把拉伸体作为漂浮附加对象返回。
use super::*;

#[test]
fn each_box_face_imprint_then_positive_or_negative_pull_has_analytical_volume() {
    for at in 0..6 {
        for distance in [0.25, -0.25] {
            let mut allocate = allocator();
            let source = solid(&mut allocate);
            let face = &source.faces[at];
            // 6×4×4棱柱：X法向面1/4面积为4，其余面为6，独立于输出网格。
            let area = if normal(face).x.abs() > 0.9 { 4.0 } else { 6.0 };
            let ring = rectangle(&source, &face.id, 0.25);
            let painted = imprint_solid_face(&source, &face.id, &ring, &[], &mut allocate).unwrap();
            let frozen = painted.source.clone();
            let pulled = pull_solid_face(
                &painted.source,
                &painted.primary_face,
                distance,
                &mut allocate,
            )
            .unwrap();
            assert_eq!(pulled.source.solids.len(), 1);
            assert_eq!(pulled.source.shells.len(), 1);
            near(volume(&pulled.source), 96.0 + area * f64::from(distance));
            assert_eq!(
                pulled.primary_faces.len(),
                1,
                "简单局部凸台/凹槽应有唯一顶盖"
            );
            assert_eq!(painted.source, frozen, "原快照必须可直接用于Undo");
            assert_eq!(pulled.source.solids[0].id, source.solids[0].id);
        }
    }
}

#[test]
fn draw_pull_draw_pull_is_continuous_and_prior_snapshots_remain_authoritative() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let face = source
        .faces
        .iter()
        .find(|face| normal(face).x > 0.9)
        .unwrap();
    let ring = rectangle(&source, &face.id, 0.25);
    let first = imprint_solid_face(&source, &face.id, &ring, &[], &mut allocate).unwrap();
    let first = pull_solid_face(&first.source, &first.primary_face, 1.0, &mut allocate).unwrap();
    near(volume(&first.source), 100.0);
    let top = &first.primary_faces[0];
    let ring = rectangle(&first.source, top, 0.25);
    let second = imprint_solid_face(&first.source, top, &ring, &[], &mut allocate).unwrap();
    let second = pull_solid_face(&second.source, &second.primary_face, 0.5, &mut allocate).unwrap();
    near(volume(&second.source), 100.5);
    assert_eq!(second.source.solids.len(), 1);
    near(volume(&first.source), 100.0);
    near(volume(&source), 96.0);
    let undo = first.source.clone();
    near(volume(&undo), 100.0);
    let redo = second.source.clone();
    near(volume(&redo), 100.5);
}

#[test]
fn repeated_pull_of_the_proven_top_face_and_invalid_distance_have_no_extra_body() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let face = source
        .faces
        .iter()
        .find(|face| normal(face).x > 0.9)
        .unwrap();
    let ring = rectangle(&source, &face.id, 0.25);
    let painted = imprint_solid_face(&source, &face.id, &ring, &[], &mut allocate).unwrap();
    let first =
        pull_solid_face(&painted.source, &painted.primary_face, 1.0, &mut allocate).unwrap();
    let second =
        pull_solid_face(&first.source, &first.primary_faces[0], 0.5, &mut allocate).unwrap();
    near(volume(&second.source), 102.0);
    assert_eq!(second.source.solids.len(), 1);
    let frozen = second.source.clone();
    for distance in [0.0, 1.0e-7, f32::INFINITY, f32::NAN, f32::MAX] {
        assert!(
            pull_solid_face(
                &second.source,
                &second.primary_faces[0],
                distance,
                &mut allocate
            )
            .is_err()
        );
        assert_eq!(second.source, frozen);
    }
}

#[test]
fn holed_imprint_pull_moves_annular_region_and_keeps_the_inner_patch_material() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let face = source
        .faces
        .iter()
        .find(|face| normal(face).x > 0.9)
        .unwrap();
    let outer = rectangle(&source, &face.id, 0.125);
    let hole = rectangle(&source, &face.id, 0.375);
    let painted = imprint_solid_face(&source, &face.id, &outer, &[hole], &mut allocate).unwrap();
    let pulled =
        pull_solid_face(&painted.source, &painted.primary_face, 0.5, &mut allocate).unwrap();
    // 3×3外环减1×1孔，8×0.5增加4；孔内原patch本来就是实体表面，未删除。
    near(volume(&pulled.source), 100.0);
    assert_eq!(pulled.source.solids.len(), 1);
    assert_eq!(pulled.primary_faces.len(), 1);
    let top = pulled
        .source
        .faces
        .iter()
        .find(|face| face.id == pulled.primary_faces[0])
        .unwrap();
    assert_eq!(top.inner_loops.len(), 1);
}
