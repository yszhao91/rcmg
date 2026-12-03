//! 外接面按真实共享Edge合壳；点接触不合壳，容器合并保稳定演化。
use super::*;
use rcmg_topo::ExactTopologyEntity as E;

fn square(origin: [f32; 3], a: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            // 同native frame下原UV可各处，避免把不同参数架混入本片同框资格。
            plane: xy(),
            outer: &[
                [origin[0], origin[1]],
                [origin[0] + 2., origin[1]],
                [origin[0] + 2., origin[1] + 2.],
                [origin[0], origin[1] + 2.],
            ],
            holes: &[],
            tolerance: 1e-5,
        },
        a,
    )
    .unwrap()
}

#[test]
fn outside_closed_cell_shares_the_original_shell_and_is_consumed_by_the_original_pull() {
    let mut allocate = allocator();
    let original = square([0.; 3], &mut allocate);
    let old_face = original.faces[0].clone();
    let old_shell = original.shells[0].id.clone();
    let old_loops = original.loops.clone();
    let mut source = original.clone();
    for pair in [[2., 0.], [4., 0.], [4., 2.], [2., 2.]].windows(2) {
        source = stroke(&source, pair[0], pair[1], &mut allocate).source;
    }
    source.to_brep().unwrap();
    assert_eq!((source.faces.len(), source.shells.len()), (2, 1));
    assert_eq!(source.shells[0].id, old_shell);
    assert_eq!(
        source.faces.iter().find(|f| f.id == old_face.id),
        Some(&old_face)
    );
    assert_eq!(
        source.loops.iter().find(|l| l.id == old_loops[0].id),
        Some(&old_loops[0])
    );
    scalar_close(total_area(&source), 8.);
    let new_face = source.faces.iter().find(|f| f.id != old_face.id).unwrap();
    let input = source.clone();
    let pulled = pull_direct_body_face(&source, &new_face.id, 1., &mut allocate).unwrap();
    pulled.source.to_brep().unwrap();
    assert_eq!(source, input);
    assert!(pulled.source.vertices.iter().any(|v| v.position[2] == 1.));
    assert_eq!(
        pulled.source.faces.iter().find(|f| f.id == old_face.id),
        Some(&old_face)
    );
}

#[test]
fn closing_an_edge_bridge_merges_two_open_shell_roots_with_explicit_identity_evolution() {
    let mut allocate = allocator();
    let left = square([0.; 3], &mut allocate);
    let right = square([4., 0., 0.], &mut allocate);
    let mut topology = left.to_brep().unwrap().topology;
    crate::api::kernel::topology::append_brep(&mut topology, &right.to_brep().unwrap().topology);
    let roots = [
        E::Shell(rcmg_topo::ShellId(0)),
        E::Shell(rcmg_topo::ShellId(1)),
    ];
    let source =
        DirectBodySource::from_brep_with_roots(&topology, 1e-5, &roots, &mut allocate).unwrap();
    let original_faces = source.faces.clone();
    let original_shells = source.shells.clone();
    let first = stroke(&source, [2., 0.], [4., 0.], &mut allocate).source;
    assert_eq!(first.shells, original_shells);
    let change = stroke(&first, [4., 2.], [2., 2.], &mut allocate);
    change.source.to_brep().unwrap();
    assert_eq!(
        (change.source.faces.len(), change.source.shells.len()),
        (3, 1)
    );
    assert_eq!(change.source.shells[0].id, original_shells[0].id);
    for original in &original_faces {
        assert_eq!(
            change.source.faces.iter().find(|f| f.id == original.id),
            Some(original)
        );
    }
    let merged = change
        .evolution
        .modified
        .iter()
        .find(|e| {
            e.source.kind == DirectBodyElementKind::Shell && e.source.id == original_shells[1].id
        })
        .unwrap();
    assert_eq!(
        merged.results,
        vec![DirectBodyElementRef {
            kind: DirectBodyElementKind::Shell,
            id: original_shells[0].id.clone(),
        }]
    );
    scalar_close(total_area(&change.source), 12.);
}

#[test]
fn a_new_cell_touching_only_an_original_vertex_remains_a_distinct_manifold_shell() {
    let mut allocate = allocator();
    let original = square([0.; 3], &mut allocate);
    let old_shell = original.shells[0].clone();
    let mut source = original.clone();
    for pair in [[2., 2.], [4., 2.], [4., 4.], [2., 4.], [2., 2.]].windows(2) {
        source = stroke(&source, pair[0], pair[1], &mut allocate).source;
    }
    source.to_brep().unwrap();
    assert_eq!((source.faces.len(), source.shells.len()), (2, 2));
    assert_eq!(
        source.shells.iter().find(|s| s.id == old_shell.id),
        Some(&old_shell)
    );
    scalar_close(total_area(&source), 8.);
}
