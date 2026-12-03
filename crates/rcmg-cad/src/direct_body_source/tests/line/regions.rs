//! 公共Root/Face同权威原子区域回归；独立解析面积、原始ID和codec读取，不冒称UI/OS。
use super::*;
mod fixture;
mod qualification;
mod shell_ownership;
mod void_cells;
use fixture::*;
#[test]
fn closed_root_region_remains_editable_with_two_nested_material_levels_and_shared_source_ids() {
    let mut allocate = allocator();
    let empty = empty(&mut allocate);
    let first = ring(
        empty,
        [[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
        &mut allocate,
    );
    assert_eq!(first.faces.len(), 1);
    scalar_close(total_area(&first), 16.);
    let old = first.clone();
    let second = ring(
        first,
        [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]],
        &mut allocate,
    );
    assert_eq!(second.faces.len(), 2);
    scalar_close(total_area(&second), 16.);
    assert_eq!(
        second
            .faces
            .iter()
            .filter(|f| f.inner_loops.len() == 1)
            .count(),
        1
    );
    let annulus = second
        .faces
        .iter()
        .find(|f| f.inner_loops.len() == 1)
        .unwrap()
        .clone();
    let third = ring(
        second,
        [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]],
        &mut allocate,
    );
    assert_eq!(third.faces.len(), 3);
    scalar_close(total_area(&third), 16.);
    assert_eq!(
        third.faces.iter().find(|f| f.id == annulus.id),
        Some(&annulus)
    );
    assert_eq!(
        third
            .faces
            .iter()
            .filter(|f| f.inner_loops.len() == 1)
            .count(),
        2
    );
    for v in &old.vertices {
        assert_eq!(third.vertices.iter().find(|n| n.id == v.id), Some(v));
    }
    for e in &old.edges {
        assert_eq!(third.edges.iter().find(|n| n.id == e.id), Some(e));
    }
    third.to_brep().unwrap();
}
#[test]
fn self_intersecting_root_bowtie_materializes_two_faces_in_two_shells_with_one_true_junction() {
    let mut allocate = allocator();
    let mut source = empty(&mut allocate);
    let p = [[-2., -1.], [2., 1.], [-2., 1.], [2., -1.]];
    for at in 0..4 {
        source = stroke(&source, p[at], p[(at + 1) % 4], &mut allocate).source;
    }
    assert_eq!(source.faces.len(), 2);
    assert_eq!(source.shells.len(), 2);
    assert_eq!(
        source
            .vertices
            .iter()
            .filter(|v| v.position == [0., 0., 0.])
            .count(),
        1
    );
    assert_eq!(source.edges.len(), 6);
    scalar_close(total_area(&source), 4.);
    let decoded = source.to_brep().unwrap();
    let report = rcmg_topo::validate_exact_brep(
        &decoded.topology,
        rcmg_topo::ExactBRepValidationOptions::default(),
    );
    assert!(report.shells.iter().all(|s| s.manifold));
}
#[test]
fn one_native_stroke_crosses_multiple_material_faces_and_extends_outside_without_dropping_other_plane_or_point()
 {
    let mut allocate = allocator();
    let source = mixed(&mut allocate);
    let unrelated = source
        .faces
        .iter()
        .find(|f| f.plane().unwrap().origin[2] == 5.)
        .unwrap()
        .clone();
    let unrelated_pc = source
        .pcurves
        .iter()
        .filter(|p| p.face_id == unrelated.id)
        .cloned()
        .collect::<Vec<_>>();
    let point = source
        .vertices
        .iter()
        .find(|v| v.position == [20., 21., 22.])
        .unwrap()
        .clone();
    let source = ring(
        source,
        [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]],
        &mut allocate,
    );
    let next = stroke(&source, [-3., 0.], [3., 0.], &mut allocate).source;
    assert_eq!(next.faces.len(), 5, "四个XY材料分区和未参与Z=5面");
    scalar_close(total_area(&next), 20.);
    assert_eq!(
        next.faces.iter().find(|f| f.id == unrelated.id),
        Some(&unrelated)
    );
    assert_eq!(
        next.pcurves
            .iter()
            .filter(|p| p.face_id == unrelated.id)
            .cloned()
            .collect::<Vec<_>>(),
        unrelated_pc
    );
    assert_eq!(
        next.vertices.iter().find(|v| v.id == point.id),
        Some(&point)
    );
    assert_eq!(
        next.roots
            .as_ref()
            .unwrap()
            .iter()
            .filter(|r| r.kind == DirectBodyElementKind::Edge)
            .count(),
        2
    );
    next.to_brep().unwrap();
}
#[test]
fn original_hole_and_preexisting_void_closed_wire_are_not_filled_by_unrelated_or_dangling_strokes()
{
    let mut allocate = allocator();
    let holes = vec![vec![[-1., -1.], [-1., 1.], [1., 1.], [1., -1.]]];
    let hole = create_planar_face(
        PlanarFaceRequest {
            plane: xy(),
            outer: &[[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
            holes: &holes,
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let original_face = hole.faces[0].clone();
    let original_pc = hole.pcurves.clone();
    let next = stroke(&hole, [5., 0.], [6., 0.], &mut allocate).source;
    assert_eq!(next.faces, vec![original_face]);
    assert_eq!(next.pcurves, original_pc);
    scalar_close(total_area(&next), 12.);
    let wire = wire_square(&mut allocate);
    let old_edges = wire.edges.clone();
    let next = stroke(&wire, [-2., -2.], [0., 0.], &mut allocate).source;
    assert!(next.faces.is_empty());
    assert!(next.loops.is_empty());
    assert!(next.shells.is_empty());
    for e in old_edges {
        assert_eq!(next.edges.iter().find(|n| n.id == e.id), Some(&e));
    }
}
#[cfg(feature = "std")]
#[test]
fn rebuilt_regions_roundtrip_original_source_codec_and_next_boundary_operation_keeps_real_ids() {
    let mut allocate = allocator();
    let e = empty(&mut allocate);
    let source = ring(
        e,
        [[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
        &mut allocate,
    );
    let split = stroke(&source, [0., -2.], [0., 2.], &mut allocate).source;
    let bytes = serde_json::to_vec(&split).unwrap();
    let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(read, split);
    read.to_brep().unwrap();
    let before = read.clone();
    let next = stroke(&read, [-3., 0.], [3., 0.], &mut allocate).source;
    assert_eq!(next.faces.len(), 4);
    scalar_close(total_area(&next), 16.);
    for v in before.vertices {
        assert_eq!(next.vertices.iter().find(|n| n.id == v.id), Some(&v));
    }
}

#[test]
fn original_face_uv_outside_polygon_and_root_plane_adapters_publish_the_same_native_region_transaction()
 {
    let mut initial = allocator();
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: xy(),
            outer: &[[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut initial,
    )
    .unwrap();
    let face = source.faces[0].id.clone();
    let before = source.clone();
    let make_allocator = || {
        let mut n = 10_000;
        move || {
            n += 1;
            format!("parallel-native-{n}")
        }
    };
    let a = changed(
        insert_planar_face_line(
            &source,
            &face,
            [-3., 0.],
            [3., 0.],
            DirectBodyLineBudget::default(),
            &mut make_allocator(),
        )
        .unwrap(),
    );
    let b = changed(
        insert_planar_root_line(
            &source,
            DirectBodyRootLineRequest {
                plane: xy(),
                start: [-3., 0.],
                end: [3., 0.],
                endpoint_vertices: [None, None],
            },
            DirectBodyLineBudget::default(),
            &mut make_allocator(),
        )
        .unwrap(),
    );
    assert_eq!(source, before);
    assert_eq!(a.source, b.source);
    assert_eq!(a.endpoint_vertices, b.endpoint_vertices);
    assert_eq!(a.inserted_edges, b.inserted_edges);
    assert_eq!(a.source.faces.len(), 2);
    scalar_close(total_area(&a.source), 16.);
    assert_eq!(
        a.source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .filter(|r| r.kind == DirectBodyElementKind::Edge)
            .count(),
        2
    );
    a.source.to_brep().unwrap();
}
