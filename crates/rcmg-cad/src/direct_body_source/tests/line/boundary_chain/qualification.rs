//! 显式Plane上的越界/孔域按新材料规则发布；近顶点和预算原子拒绝保持。
use super::*;
#[test]
fn outside_and_hole_strokes_are_real_edits_while_near_identity_and_budget_remain_atomic() {
    let mut allocate = allocator();
    let before = rectangle(&mut allocate);
    let face = before.faces[0].id.clone();
    for (pair, faces) in [([[-0.5, 1.], [1., 1.]], 1), ([[0., 1.], [2.5, 1.]], 2)] {
        let result = draw(&before, &face, pair[0], pair[1], &mut allocate);
        result.source.to_brep().unwrap();
        assert_eq!(result.source.faces.len(), faces);
        assert_eq!(result.inserted_edges.len(), 2);
        old_vertices(&before, &result.source);
        scalar_close(
            result
                .source
                .faces
                .iter()
                .map(|f| area(&result.source, &f.id))
                .sum(),
            4.,
        );
    }
    let frozen = before.clone();
    assert!(matches!(
        insert_planar_face_line(
            &before,
            &face,
            [0., 0.000001],
            [1., 1.],
            Default::default(),
            &mut || panic!("近而不同旧Vertex不授身份，拒绝不得申请ID"),
        ),
        Err(DirectBodyLineError::UncertifiedJunction)
    ));
    assert_eq!(before, frozen);
    let with_hole = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0., 0., 2.],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[vec![[0.75, 0.75], [1.25, 0.75], [1.25, 1.25], [0.75, 1.25]]],
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let original = with_hole.clone();
    for (pair, faces, edges, total) in [
        ([[0.75, 1.], [0.5, 1.]], 1, 1, 3.75),
        ([[0., 1.], [2., 1.]], 4, 3, 4.),
    ] {
        let result = draw(
            &with_hole,
            &with_hole.faces[0].id,
            pair[0],
            pair[1],
            &mut allocate,
        );
        result.source.to_brep().unwrap();
        assert_eq!(
            (result.source.faces.len(), result.inserted_edges.len()),
            (faces, edges)
        );
        old_vertices(&with_hole, &result.source);
        scalar_close(
            result
                .source
                .faces
                .iter()
                .map(|f| area(&result.source, &f.id))
                .sum(),
            total,
        );
        assert_eq!(with_hole, original);
    }
    let budget = DirectBodyLineBudget {
        max_plane_edges: 4,
        ..Default::default()
    };
    assert!(matches!(
        insert_planar_face_line(&before, &face, [0., 1.], [1., 1.], budget, &mut || panic!(
            "预算先于ID"
        ),),
        Err(DirectBodyLineError::Budget)
    ));
    assert_eq!(before, frozen);
}
