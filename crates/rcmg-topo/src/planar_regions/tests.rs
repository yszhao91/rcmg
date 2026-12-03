//! 装配/压实的独立原表断言；尚不替代Line作者、面积核或正常App验收。
mod fixture;
mod frames;
mod read_only;
use super::*;
use crate::*;
use alloc::{format, vec};
use fixture::*;
use rcmg_core::XYZ;
#[test]
fn nested_regions_keep_annular_and_inner_face_with_original_vertices_edges_and_outer_loop() {
    let mut t = BRepTopology::new();
    let outer = square(&mut t, [-2., -2.], 4., 0.);
    let old = add_face(&mut t, &outer, 0.);
    let old_loop = t.faces[old.0].outer_loop;
    let inner = square(&mut t, [-1., -1.], 2., 0.);
    let unrelated = square(&mut t, [8., 8.], 1., 3.);
    let other = add_face(&mut t, &unrelated, 3.);
    let point = t.add_vertex(XYZ::new(11., 12., 13.));
    let old_v = format!("{:?}", t.vertices);
    let old_e = format!("{:?}", t.edges);
    let old_other = format!("{:?}", t.faces[other.0]);
    let report = assemble_planar_brep_regions_in_place(
        &mut t,
        &plane(0.),
        FaceOrientation::Forward,
        &[old],
        &[
            PlanarBRepRegion {
                outer: outer.clone(),
                inner: vec![reversed(&inner)],
            },
            PlanarBRepRegion {
                outer: inner,
                inner: vec![],
            },
        ],
        4096,
    )
    .unwrap();
    assert_eq!(report.faces.len(), 2);
    assert_eq!(report.created_faces.len(), 2);
    assert_eq!(report.loops[0][0], old_loop);
    assert_eq!(report.created_loops.len(), 2);
    assert_eq!(format!("{:?}", t.vertices), old_v);
    assert_eq!(format!("{:?}", t.edges), old_e);
    assert_eq!(format!("{:?}", t.faces[other.0]), old_other);
    let roots = [
        ExactTopologyEntity::Face(report.faces[0]),
        ExactTopologyEntity::Face(report.faces[1]),
        ExactTopologyEntity::Face(other),
        ExactTopologyEntity::Vertex(point),
    ];
    let compact = extract_exact_brep_from_roots(
        &t,
        &roots,
        exact_validation::ExactBRepRootPolicy::RequireSolidOwner,
        4096,
    )
    .unwrap();
    assert_eq!(compact.topology.faces.len(), 3);
    assert_eq!(compact.report.map.faces[old.0], None, "仅退役变化的原Face");
    assert!(compact.report.map.loops[old_loop.0].is_some());
    assert!(compact.report.map.vertices.iter().all(Option::is_some));
    assert!(compact.report.map.edges.iter().all(Option::is_some));
    let annulus = &compact.topology.faces[compact.report.map.faces[report.faces[0].0].unwrap().0];
    let core = &compact.topology.faces[compact.report.map.faces[report.faces[1].0].unwrap().0];
    assert_eq!(annulus.inner_loops.len(), 1);
    assert!(core.inner_loops.is_empty());
    assert_eq!(compact.topology.pcurves.len(), 16);
}
#[test]
fn cyclic_rotation_reuses_exact_old_face_loop_and_native_pcurve_without_appending() {
    let mut t = BRepTopology::new();
    let mut ring = square(&mut t, [0., 0.], 2., 0.);
    let face = add_face(&mut t, &ring, 0.);
    let before = format!("{t:?}");
    ring.rotate_left(2);
    let result = assemble_planar_brep_regions_in_place(
        &mut t,
        &plane(0.),
        FaceOrientation::Forward,
        &[face],
        &[PlanarBRepRegion {
            outer: ring,
            inner: vec![],
        }],
        4096,
    )
    .unwrap();
    assert_eq!(result.faces, vec![face]);
    assert!(result.created_faces.is_empty());
    assert!(result.created_loops.is_empty());
    assert_eq!(format!("{t:?}"), before);
}
#[test]
fn broken_pcurve_duplicate_region_disconnected_loop_and_budget_reject_before_mutation() {
    let mut t = BRepTopology::new();
    let ring = square(&mut t, [0., 0.], 2., 0.);
    let face = add_face(&mut t, &ring, 0.);
    let before = format!("{t:?}");
    let good = PlanarBRepRegion {
        outer: ring.clone(),
        inner: vec![],
    };
    let mut bad = good.clone();
    bad.outer[0].parameter_range = (0., 1.);
    let mut disconnected = good.clone();
    disconnected.outer.swap(0, 1);
    for regions in [
        vec![bad],
        vec![disconnected],
        vec![good.clone(), good.clone()],
    ] {
        assert!(
            assemble_planar_brep_regions_in_place(
                &mut t,
                &plane(0.),
                FaceOrientation::Forward,
                &[face],
                &regions,
                4096
            )
            .is_err()
        );
        assert_eq!(format!("{t:?}"), before);
    }
    assert_eq!(
        assemble_planar_brep_regions_in_place(
            &mut t,
            &plane(0.),
            FaceOrientation::Forward,
            &[face],
            &[good],
            1
        )
        .unwrap_err(),
        PlanarBRepRegionError::Budget
    );
    assert_eq!(format!("{t:?}"), before);
}

#[test]
fn point_contact_bowtie_regions_keep_one_vertex_but_two_manifold_shells_not_one_invalid_fan() {
    let mut t = BRepTopology::new();
    let v = [[0., 0.], [2., 1.], [-2., 1.], [-2., -1.], [2., -1.]]
        .map(|p| t.add_vertex(XYZ::new(p[0], p[1], 0.)));
    let rings = [[v[0], v[1], v[2]], [v[0], v[3], v[4]]].map(|vertices| {
        (0..3)
            .map(|at| {
                let a = t.vertices[vertices[at].0].point;
                let b = t.vertices[vertices[(at + 1) % 3].0].point;
                let e = t.add_edge(
                    vertices[at],
                    vertices[(at + 1) % 3],
                    CurveGeometry::Line { start: a, end: b },
                    (0., 1.),
                );
                FaceSplitOccurrence {
                    edge: OrientedEdge::forward(e),
                    pcurve: ParametricCurve2D::Line {
                        origin: [a.x, a.y],
                        direction: [b.x - a.x, b.y - a.y],
                    },
                    parameter_range: (0., 1.),
                }
            })
            .collect::<alloc::vec::Vec<_>>()
    });
    let result = assemble_planar_brep_regions_in_place(
        &mut t,
        &plane(0.),
        FaceOrientation::Forward,
        &[],
        &rings.map(|outer| PlanarBRepRegion {
            outer,
            inner: vec![],
        }),
        4096,
    )
    .unwrap();
    let occurrences = result
        .faces
        .iter()
        .flat_map(|&f| {
            t.loops[t.faces[f.0].outer_loop.0]
                .edges
                .iter()
                .copied()
                .map(move |e| (f, e))
        })
        .collect::<alloc::vec::Vec<_>>();
    let components = partition_brep_face_incidence(&t, &result.faces, occurrences, 4096).unwrap();
    assert_eq!(components.len(), 2);
    assert!(components.iter().all(|c| !c.closed));
    assert_eq!(
        t.vertices.len(),
        5,
        "交点必须同一真实Vertex，不能复制为两个点以过流形检查"
    );
    for c in components {
        let shell = t.add_shell(c.closed);
        t.shells[shell.0].faces = c.faces;
    }
    let report = validate_exact_brep(&t, ExactBRepValidationOptions::default());
    assert!(report.shells.iter().all(|s| s.manifold));
    assert!(!report.issues.iter().any(|i| matches!(
        i.kind,
        ExactBRepValidationIssueKind::NonManifoldVertex { .. }
    )));
    t.shells.clear();
    let shell = t.add_shell(false);
    t.shells[shell.0].faces = result.faces;
    let bad = validate_exact_brep(&t, ExactBRepValidationOptions::default());
    assert!(bad.issues.iter().any(|i|matches!(i.kind,ExactBRepValidationIssueKind::NonManifoldVertex{vertex_id,..} if vertex_id==v[0])));
}

#[test]
fn result_entry_budget_includes_appended_loops_faces_and_pcurve_relations_before_mutation() {
    let mut t = BRepTopology::new();
    let ring = square(&mut t, [0., 0.], 2., 0.);
    assert_eq!(exact_brep_entry_count(&t).unwrap(), 16);
    let before = format!("{t:?}");
    let region = PlanarBRepRegion {
        outer: ring,
        inner: vec![],
    };
    // 输入16+1 region+4 uses=21，但结果还有L1/F1/PC4及4+1+12关联，共39。
    assert_eq!(
        assemble_planar_brep_regions_in_place(
            &mut t,
            &plane(0.),
            FaceOrientation::Forward,
            &[],
            core::slice::from_ref(&region),
            38
        )
        .unwrap_err(),
        PlanarBRepRegionError::Budget
    );
    assert_eq!(format!("{t:?}"), before, "预算拒绝必须发生在任何append之前");
    let result = assemble_planar_brep_regions_in_place(
        &mut t,
        &plane(0.),
        FaceOrientation::Forward,
        &[],
        &[region],
        39,
    )
    .unwrap();
    assert_eq!(result.created_faces.len(), 1);
    assert_eq!(result.created_loops.len(), 1);
    assert_eq!(exact_brep_entry_count(&t).unwrap(), 39);
}
