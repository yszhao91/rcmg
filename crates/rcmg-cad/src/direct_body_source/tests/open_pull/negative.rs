//! 不能证明不碰撞的方向和恶意重叠来源不得被拓扑有效标志放过。
use super::*;

#[test]
fn open_shell_pull_rejects_zero_nonfinite_and_non_support_faces_without_changing_source() {
    let mut allocate = allocator();
    let source = partition(&mut allocate);
    let before = source.source.clone();
    // 合法负向及其真实碰撞由direct_open_pull_signed覆盖，不混入非法输入门。
    for distance in [0., f32::NAN, f32::INFINITY] {
        assert!(
            pull_open_shell_face(
                &source.source,
                &source.primary_face,
                distance,
                &mut allocate
            )
            .is_err()
        );
        assert_eq!(source.source, before);
    }
    let raised =
        pull_open_shell_face(&source.source, &source.primary_face, 1., &mut allocate).unwrap();
    let wall = raised
        .source
        .faces
        .iter()
        .find(|face| normal(face).x.abs() < 0.5)
        .unwrap();
    assert!(matches!(
        pull_open_shell_face(&raised.source, &wall.id, 1., &mut allocate),
        Err(DirectBodySourceError::OpenShellPullUnsupported(_))
    ));
}

#[test]
fn open_shell_pull_uses_actual_face_sense_and_nonunit_skew_native_axes() {
    let mut allocate = allocator();
    let mut original = face(&[], &mut allocate);
    original.faces[0].reversed = true;
    let split = imprint_planar_face(
        &original,
        &original.faces[0].id,
        &[[1.5, 1.5], [2.5, 1.5], [2.5, 2.5], [1.5, 2.5]],
        &[],
        &mut allocate,
    )
    .unwrap();
    let raised =
        pull_open_shell_face(&split.source, &split.primary_face, 1., &mut allocate).unwrap();
    let cap = raised
        .source
        .faces
        .iter()
        .find(|face| face.id == raised.primary_face)
        .unwrap();
    near(cap.plane().unwrap().origin[0], 9.);
    near(area(&raised.source), 20.);
    let frame = DirectBodyPlane {
        origin: [10., 20., 30.],
        u_axis: [0., -2., 0.],
        v_axis: [0., 1., 3.],
    };
    let skew = create_planar_face(
        PlanarFaceRequest {
            plane: frame,
            outer: &square(),
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let split = imprint_planar_face(
        &skew,
        &skew.faces[0].id,
        &[[1.5, 1.5], [2.5, 1.5], [2.5, 2.5], [1.5, 2.5]],
        &[],
        &mut allocate,
    )
    .unwrap();
    let raised =
        pull_open_shell_face(&split.source, &split.primary_face, 1., &mut allocate).unwrap();
    near(area(&raised.source), 96. + 2. * (2. + 10_f64.sqrt()));
    open_disk(&raised.source);
    let cap = raised
        .source
        .faces
        .iter()
        .find(|face| face.id == raised.primary_face)
        .unwrap();
    near(cap.plane().unwrap().origin[0], 9.);
}

#[test]
fn topologically_valid_but_coplanar_overlapping_flap_is_explicitly_refused() {
    use crate::exact_brep_sewing::*;
    let mut allocate = allocator();
    let partition = partition(&mut allocate);
    let original = partition.source.to_brep().unwrap();
    let patch = FaceId(original.index[&partition.primary_face].index);
    let flap = create_planar_face(
        PlanarFaceRequest {
            plane: plane(),
            outer: &[[0., 0.], [4., 0.], [4., 3.], [0., 3.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut allocate,
    )
    .unwrap()
    .to_brep()
    .unwrap();
    let sewn = sew_brep_faces(
        &[
            ExactBRepSewingInput {
                source_name: "original",
                topology: &original.topology,
                faces: original.topology.faces.iter().map(|face| face.id).collect(),
            },
            ExactBRepSewingInput {
                source_name: "flap",
                topology: &flap.topology,
                faces: vec![FaceId(0)],
            },
        ],
        ExactBRepSewingOptions {
            create_solids: false,
            ..Default::default()
        },
    )
    .unwrap();
    let selected = sewn.input_maps[0]
        .faces
        .iter()
        .find(|(source, _)| *source == patch)
        .unwrap()
        .1;
    let malformed = DirectBodySource::from_brep(&sewn.topology, 1.0e-5, &mut allocate).unwrap();
    let selected = malformed.faces[selected.0].id.clone();
    let before = malformed.clone();
    assert!(
        matches!(pull_open_shell_face(&malformed,&selected,1.,&mut allocate),
        Err(DirectBodySourceError::OpenShellPullUnsupported(reason)) if reason.contains("正面积重叠"))
    );
    assert_eq!(malformed, before);
}
