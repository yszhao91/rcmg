//! 真实直接源印刻：输入绕向不能泄漏为倒序BRep区间，孔归属和实体体积保持。
use crate::direct_body_source::{
    DirectBodyElementKind, DirectBodyElementRef, DirectBodyPlane, DirectBodyReferenceResolution,
    DirectBodySource, PlanarFaceRequest, create_planar_face, extrude_open_face,
    imprint_planar_face,
};
use alloc::{format, string::String, vec, vec::Vec};

fn allocator() -> impl FnMut() -> String {
    let mut next = 0;
    move || {
        next += 1;
        format!("winding-{next}")
    }
}
fn square(half: f32, reversed: bool) -> Vec<[f32; 2]> {
    let mut points = vec![[-half, -half], [half, -half], [half, half], [-half, half]];
    if reversed {
        points.reverse();
    }
    points
}
fn face(holes: &[Vec<[f32; 2]>], allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &square(4., false),
            holes,
            tolerance: 1.0e-5,
        },
        allocate,
    )
    .unwrap()
}
fn increasing_ranges(source: &DirectBodySource) {
    let decoded = source.to_brep().unwrap();
    for edge in &decoded.topology.edges {
        assert!(edge.parameter_range.0 < edge.parameter_range.1);
    }
    for curve in &decoded.topology.pcurves {
        assert!(curve.parameter_range.0 < curve.parameter_range.1);
        assert_eq!(
            curve.parameter_range,
            decoded.topology.edges[curve.edge_id.0].parameter_range
        );
    }
}
fn volume(source: &DirectBodySource) -> f64 {
    let topology = source.to_brep().unwrap().topology;
    let report = crate::audit_exact_solid(
        &topology,
        crate::ExactSolidAuditOptions::for_feature_result(&topology),
    );
    assert!(report.is_valid(), "{:?}", report.issues);
    report.mass_properties.unwrap().volume
}

#[test]
fn either_input_winding_preserves_captured_existing_hole_and_native_edge_direction() {
    let mut allocate = allocator();
    let source = face(&[square(0.5, true)], &mut allocate);
    let before = source.clone();
    for reversed in [false, true] {
        let result = imprint_planar_face(
            &source,
            &source.faces[0].id,
            &square(2., reversed),
            &[],
            &mut allocate,
        )
        .unwrap();
        increasing_ranges(&result.source);
        let inside = result
            .source
            .faces
            .iter()
            .find(|face| face.id == result.primary_face)
            .unwrap();
        assert_eq!(inside.inner_loops.len(), 1, "原孔必须捕获到内侧面");
        let outside = result
            .source
            .faces
            .iter()
            .find(|face| face.id != result.primary_face)
            .unwrap();
        assert_eq!(
            outside.inner_loops.len(),
            1,
            "外侧只有新分隔孔，不能重复持有原孔"
        );
        assert_eq!(result.source.faces.len(), 2);
        let topology = result.source.to_brep().unwrap().topology;
        assert_eq!(
            topology
                .faces
                .iter()
                .map(|face| face.inner_loops.len())
                .sum::<usize>(),
            2
        );
        assert_eq!(source, before);
    }
}

#[test]
fn clockwise_outer_and_holes_keep_one_solid_exact_volume_and_explicit_face_evolution() {
    let mut allocate = allocator();
    let open = face(&[], &mut allocate);
    let source = extrude_open_face(&open, &open.faces[0].id, 2., &mut allocate)
        .unwrap()
        .source;
    let top = source
        .faces
        .iter()
        .find(|face| (face.plane().unwrap().origin[2] - 2.).abs() < 1.0e-5)
        .unwrap();
    let before = source.clone();
    for reverse_outer in [false, true] {
        for reverse_hole in [false, true] {
            let result = imprint_planar_face(
                &source,
                &top.id,
                &square(2., reverse_outer),
                &[square(1., reverse_hole)],
                &mut allocate,
            )
            .unwrap();
            increasing_ranges(&result.source);
            assert_eq!(result.source.solids.len(), 1);
            assert!((volume(&result.source) - 128.).abs() < 1.0e-4);
            let primary = result
                .source
                .faces
                .iter()
                .find(|face| face.id == result.primary_face)
                .unwrap();
            assert_eq!(primary.inner_loops.len(), 1);
            let DirectBodyReferenceResolution::Ambiguous(successors) =
                result.evolution.resolve(&DirectBodyElementRef {
                    kind: DirectBodyElementKind::Face,
                    id: top.id.clone(),
                })
            else {
                panic!("原面被分成外侧、带孔patch及孔内patch，旧ID不能假保留");
            };
            assert_eq!(successors.len(), 3);
            assert!(successors.iter().all(|face| face.id != top.id));
            assert!(successors.iter().any(|face| face.id == result.primary_face));
            assert_eq!(source, before);
        }
    }
}
