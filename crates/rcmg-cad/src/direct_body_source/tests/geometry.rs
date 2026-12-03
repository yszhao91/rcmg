//! 明确的凹轮廓/孔环面积与三维体积oracle，不从被测三角化回推期望值。

use super::*;

#[test]
fn concave_and_holed_faces_extrude_both_directions_with_independent_volume_oracles() {
    let concave = vec![
        [0.0, 0.0],
        [4.0, 0.0],
        [4.0, 1.0],
        [1.0, 1.0],
        [1.0, 4.0],
        [0.0, 4.0],
    ];
    for (outer, holes, area) in [(concave, vec![], 7.0), (square(), vec![hole()], 12.0)] {
        for distance in [2.0, -2.0] {
            let mut allocate = allocator();
            let source = create_planar_face(
                PlanarFaceRequest {
                    plane: plane(),
                    outer: &outer,
                    holes: &holes,
                    tolerance: 1.0e-5,
                },
                &mut allocate,
            )
            .unwrap();
            assert!(source.solids.is_empty());
            assert_eq!(source.faces.len(), 1);
            assert_eq!(source.faces[0].inner_loops.len(), holes.len());
            let result =
                extrude_open_face(&source, &source.faces[0].id, distance, &mut allocate).unwrap();
            let decoded = result.source.to_brep().unwrap();
            let report = crate::audit_exact_solid(
                &decoded.topology,
                crate::ExactSolidAuditOptions::for_feature_result(&decoded.topology),
            );
            assert!(report.is_valid(), "{:?}", report.issues);
            let mass = report.mass_properties.unwrap();
            near(mass.volume, area * distance.abs());
            near(mass.centroid[0], 10.0 + distance * 0.5);
            assert_eq!(result.source.solids.len(), 1);
            assert!(result.source.shells.iter().all(|shell| shell.closed));
            assert!(
                result
                    .source
                    .faces
                    .iter()
                    .any(|face| face.id == result.primary_face)
            );
        }
    }
}

#[test]
fn invalid_contours_and_frames_never_become_an_author_source() {
    let bowtie = vec![[0.0, 0.0], [3.0, 3.0], [0.0, 3.0], [3.0, 0.0]];
    let duplicate = vec![[0.0, 0.0], [4.0, 0.0], [4.0, 0.0], [0.0, 4.0]];
    for outer in [bowtie, duplicate, vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]] {
        assert!(
            create_planar_face(
                PlanarFaceRequest {
                    plane: plane(),
                    outer: &outer,
                    holes: &[],
                    tolerance: 1.0e-5
                },
                &mut allocator()
            )
            .is_err()
        );
    }
    for holes in [
        vec![vec![[5.0, 5.0], [5.0, 6.0], [6.0, 6.0], [6.0, 5.0]]],
        vec![vec![[0.0, 1.0], [0.0, 3.0], [2.0, 3.0], [2.0, 1.0]]],
        vec![hole(), hole()],
    ] {
        assert!(
            create_planar_face(
                PlanarFaceRequest {
                    plane: plane(),
                    outer: &square(),
                    holes: &holes,
                    tolerance: 1.0e-5
                },
                &mut allocator()
            )
            .is_err()
        );
    }
    let mut invalid_plane = plane();
    invalid_plane.v_axis = invalid_plane.u_axis;
    assert!(
        create_planar_face(
            PlanarFaceRequest {
                plane: invalid_plane,
                outer: &square(),
                holes: &[],
                tolerance: 1.0e-5
            },
            &mut allocator()
        )
        .is_err()
    );
}

#[test]
fn unsupported_closed_source_stale_face_zero_and_overflow_leave_input_unchanged() {
    let mut allocate = allocator();
    let source = face(&[], &mut allocate);
    let before = source.clone();
    for distance in [0.0, f32::NAN, f32::INFINITY, 1.0e-7] {
        assert!(extrude_open_face(&source, &source.faces[0].id, distance, &mut allocate).is_err());
        assert_eq!(source, before);
    }
    assert!(matches!(
        extrude_open_face(&source, "stale", 1.0, &mut allocate),
        Err(DirectBodySourceError::MissingReference(_))
    ));
    let result = extrude_open_face(&source, &source.faces[0].id, 1.0, &mut allocate).unwrap();
    assert!(matches!(
        extrude_open_face(&result.source, &result.primary_face, 1.0, &mut allocate),
        Err(DirectBodySourceError::NotSingleOpenFace)
    ));
    assert_eq!(source, before);
    // 回退后的计数器不是可接受ID分配器：不能把旧引用悄悄重绑到新来源。
    assert!(matches!(
        extrude_open_face(&source, &source.faces[0].id, 1.0, &mut allocator()),
        Err(DirectBodySourceError::InvalidStableId(_))
    ));
}

mod winding;
