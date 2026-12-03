//! 开放壳局部拉升独立面积/边界/Euler及稳定引用oracle，不用假体积证明开放面。
use super::*;
use crate::exact_face_area::{ExactFaceAreaOptions, measure_face_area};
use alloc::collections::BTreeMap;
use rcmg_topo::{ExactBRepValidationOptions, FaceId};
mod negative;
mod persistence;
mod qualification;

fn partition(allocate: &mut impl FnMut() -> String) -> DirectBodyEditResult {
    let source = face(&[], allocate);
    imprint_planar_face(
        &source,
        &source.faces[0].id,
        &[[1.5, 1.5], [2.5, 1.5], [2.5, 2.5], [1.5, 2.5]],
        &[],
        allocate,
    )
    .unwrap()
}
fn area(source: &DirectBodySource) -> f64 {
    let topology = source.to_brep().unwrap().topology;
    topology
        .faces
        .iter()
        .map(|face| {
            measure_face_area(
                &topology,
                face.id,
                ExactFaceAreaOptions {
                    integration_tolerance: 1.0e-4,
                    ..Default::default()
                },
            )
            .unwrap()
        })
        .sum()
}
fn edge_uses(source: &DirectBodySource) -> BTreeMap<String, usize> {
    let loops = source
        .loops
        .iter()
        .map(|ring| (&ring.id, ring))
        .collect::<BTreeMap<_, _>>();
    let mut uses = BTreeMap::new();
    for face in &source.faces {
        for ring in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
            for edge in &loops[ring].edges {
                *uses.entry(edge.edge_id.clone()).or_default() += 1;
            }
        }
    }
    uses
}
fn boundary_length(source: &DirectBodySource) -> f64 {
    let uses = edge_uses(source);
    let vertices = source
        .vertices
        .iter()
        .map(|vertex| (&vertex.id, vertex))
        .collect::<BTreeMap<_, _>>();
    source
        .edges
        .iter()
        .filter(|edge| uses[&edge.id] == 1)
        .map(|edge| {
            let a = vertices[&edge.start_vertex].position;
            let b = vertices[&edge.end_vertex].position;
            (f64::from(a[0]) - f64::from(b[0]))
                .hypot(f64::from(a[1]) - f64::from(b[1]))
                .hypot(f64::from(a[2]) - f64::from(b[2]))
        })
        .sum()
}
fn open_disk(source: &DirectBodySource) {
    let topology = source.to_brep().unwrap().topology;
    assert!(topology.solids.is_empty());
    assert_eq!(topology.shells.len(), 1);
    assert!(!topology.shells[0].closed);
    let uses = edge_uses(source);
    assert!(uses.values().all(|count| *count <= 2));
    assert_eq!(uses.values().filter(|count| **count == 1).count(), 4);
    let inner = source
        .faces
        .iter()
        .map(|face| face.inner_loops.len())
        .sum::<usize>();
    assert_eq!(
        source.vertices.len() as isize - source.edges.len() as isize + source.faces.len() as isize
            - inner as isize,
        1
    );
    let report = rcmg_topo::validate_exact_brep(
        &topology,
        ExactBRepValidationOptions {
            require_pcurves: true,
            reject_orphans: false,
            allow_nonmanifold: false,
            ..Default::default()
        },
    );
    assert!(report.is_valid(), "{:?}", report.issues);
}

#[test]
fn interior_patch_pull_preserves_open_disk_outer_boundary_base_ids_and_every_other_face() {
    let mut allocate = allocator();
    let original = partition(&mut allocate);
    near(area(&original.source), 16.);
    let old_face = original
        .source
        .faces
        .iter()
        .find(|face| face.id == original.primary_face)
        .unwrap();
    let old_loop = old_face.outer_loop.clone();
    let changed =
        pull_open_shell_face(&original.source, &original.primary_face, 1., &mut allocate).unwrap();
    near(area(&changed.source), 20.);
    near(boundary_length(&changed.source), 16.);
    open_disk(&changed.source);
    assert_eq!(changed.source.shells[0].id, original.source.shells[0].id);
    let index = changed.source.to_brep().unwrap().index;
    for vertex in &original.source.vertices {
        assert!(index.contains_key(&vertex.id));
    }
    for edge in &original.source.edges {
        assert!(index.contains_key(&edge.id));
    }
    for face in original
        .source
        .faces
        .iter()
        .filter(|face| face.id != original.primary_face)
    {
        assert!(index.contains_key(&face.id));
    }
    assert!(!index.contains_key(&original.primary_face));
    assert!(!index.contains_key(&old_loop));
    let reference = DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: original.primary_face.clone(),
    };
    assert_eq!(
        changed.evolution.resolve(&reference),
        DirectBodyReferenceResolution::Replaced(DirectBodyElementRef {
            kind: DirectBodyElementKind::Face,
            id: changed.primary_face.clone()
        })
    );
    let cap = &changed.source.faces[index[&changed.primary_face].index];
    near(cap.plane().unwrap().origin[0], 11.);
}

#[test]
fn new_open_shell_cap_can_be_split_and_pulled_again_without_a_bottom_cover() {
    let mut allocate = allocator();
    let original = partition(&mut allocate);
    let raised =
        pull_open_shell_face(&original.source, &original.primary_face, 1., &mut allocate).unwrap();
    let ring = rectangle(&raised.source, &raised.primary_face, 0.25);
    let split = imprint_planar_face(
        &raised.source,
        &raised.primary_face,
        &ring,
        &[],
        &mut allocate,
    )
    .unwrap();
    let next =
        pull_open_shell_face(&split.source, &split.primary_face, 0.5, &mut allocate).unwrap();
    near(area(&next.source), 21.);
    near(boundary_length(&next.source), 16.);
    open_disk(&next.source);
}

#[test]
fn patch_next_to_an_existing_hole_keeps_that_hole_and_all_open_boundary_lengths() {
    let mut allocate = allocator();
    let original = face(&[hole()], &mut allocate);
    let painted = imprint_planar_face(
        &original,
        &original.faces[0].id,
        &[[0.1, 0.1], [0.6, 0.1], [0.6, 0.6], [0.1, 0.6]],
        &[],
        &mut allocate,
    )
    .unwrap();
    let raised =
        pull_open_shell_face(&painted.source, &painted.primary_face, 1., &mut allocate).unwrap();
    near(area(&raised.source), 14.);
    near(boundary_length(&raised.source), 24.);
    assert!(raised.source.solids.is_empty());
    assert_eq!(
        edge_uses(&raised.source)
            .values()
            .filter(|count| **count == 1)
            .count(),
        8
    );
    let inner = raised
        .source
        .faces
        .iter()
        .map(|face| face.inner_loops.len())
        .sum::<usize>();
    assert_eq!(
        raised.source.vertices.len() as isize - raised.source.edges.len() as isize
            + raised.source.faces.len() as isize
            - inner as isize,
        0
    );
}

#[cfg(all(feature = "std", feature = "serde_json"))]
mod repartition;
