//! 体积oracle必须先核完整混合作者，再单独审核闭Solid；不减完整codec负控。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ExactTopologyEntity};

#[test]
fn volume_oracle_validates_all_roots_before_extracting_the_single_solid() {
    let mut allocate = allocator();
    let source = solid(&mut allocate);
    let mut topology = source.to_brep().unwrap().topology;
    let a = topology.add_vertex(XYZ::new(200., 300., 400.));
    let b = topology.add_vertex(XYZ::new(201., 300., 400.));
    topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: topology.vertices[a.0].point,
            end: topology.vertices[b.0].point,
        },
        (0., 1.),
    );
    topology.add_vertex(XYZ::new(300., 400., 500.));
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots(&topology).unwrap();
    let mixed = DirectBodySource::from_brep_with_roots(
        &topology,
        source.tolerance,
        roots.roots(),
        &mut allocate,
    )
    .unwrap();
    let snapshot = mixed.clone();
    assert!(roots.roots().contains(&ExactTopologyEntity::Solid(0)));
    assert_eq!(roots.roots().len(), 3);
    // 全源Solid专用审核不接受散根，不代表作者codec错误；原实体本身仍须严格合格。
    assert!(
        !crate::audit_exact_solid(
            &topology,
            crate::ExactSolidAuditOptions::for_feature_result(&topology)
        )
        .is_valid()
    );
    near(checked_volume(&mixed).unwrap(), 96.);
    assert_eq!(mixed, snapshot);

    let mut omitted = mixed.clone();
    omitted
        .roots
        .as_mut()
        .unwrap()
        .retain(|r| r.kind != DirectBodyElementKind::Vertex);
    assert!(matches!(
        checked_volume(&omitted),
        Err(DirectBodySourceError::Roots(_))
    ));
    let mut dangling = mixed.clone();
    dangling.edges.last_mut().unwrap().end_vertex = String::from("missing-wire-vertex");
    assert!(matches!(
        checked_volume(&dangling),
        Err(DirectBodySourceError::MissingReference(_))
    ));
    let mut invalid_point = mixed.clone();
    invalid_point.vertices.last_mut().unwrap().position[0] = f32::NAN;
    assert!(checked_volume(&invalid_point).is_err());
    assert_eq!(mixed, snapshot);
}
