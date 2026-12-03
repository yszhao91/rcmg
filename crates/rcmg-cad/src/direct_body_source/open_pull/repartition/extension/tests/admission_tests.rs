//! 原资格之外必须保留原Sewing能力；不把未规整当NoOp或删除保护线。
use super::*;
#[test]
fn real_frontier_is_ready_but_shared_root_vertex_and_extra_owner_are_not_regularized() {
    let source = source();
    inspect(&source, &[], |r, context| {
        assert!(matches!(
            prepare(r, context, -0.25).unwrap(),
            Admission::Ready(_)
        ))
    });
    let protected = vec!["live_pull_step_02_plus_quarter_1".into()];
    inspect(&source, &protected, |r, context| {
        assert!(matches!(
            prepare(r, context, -0.25).unwrap(),
            Admission::NotApplied(Reason::ContractNotCovered)
        ))
    });
    inspect(&source, &[], |r, context| {
        let mut changed = r.decoded.clone();
        let mut target = changed.topology.faces[r.selected.0].clone();
        target.id = FaceId(changed.topology.faces.len());
        changed.topology.faces.push(target);
        let request = Request {
            decoded: &changed,
            ..Request {
                source: r.source,
                decoded: r.decoded,
                prepared: r.prepared,
                extruded: r.extruded,
                selected: r.selected,
                protected: r.protected,
            }
        };
        assert!(matches!(
            prepare(&request, context, -0.25).unwrap(),
            Admission::NotApplied(Reason::ContractNotCovered)
        ));
    });
}
#[test]
fn source_errors_are_not_downgraded_and_only_extra_certificate_failures_are_soft() {
    for error in [
        partition_error(LineError::Budget),
        partition_error(LineError::UncertifiedJunction),
        partition_error(LineError::UnsupportedIntersection),
    ] {
        assert!(matches!(
            classify(Err(error)).unwrap(),
            Admission::NotApplied(Reason::ExtraCertificate(_))
        ));
    }
    assert!(matches!(
        classify(Err(Error::InvalidTopology("broken"))),
        Err(Error::InvalidTopology("broken"))
    ));
    assert!(matches!(
        classify(Err(Error::PlanarCoordinates(
            crate::exact_planar_pcurve::PlanarPCurveError::InvalidFrame
        ))),
        Err(Error::PlanarCoordinates(_))
    ));
}
#[test]
fn unchanged_public_sewing_fallback_has_the_original_layer_when_full_carrier_is_exceeded() {
    let source = source();
    // 原cap=-3.2686529，旧fullsupport下端=-4.0186529；-1明确越域，仍保原合法Sewing。
    let result =
        super::super::super::super::pull_open_shell_face(&source, CAP, -1.0, &mut allocate())
            .unwrap();
    assert_eq!(
        (
            result.source.vertices.len(),
            result.source.edges.len(),
            result.source.faces.len()
        ),
        (44, 75, 32)
    );
    result.source.to_brep().unwrap();
}

#[test]
fn extra_non_coplanar_wall_is_outside_regularization_instead_of_being_flattened() {
    let source = source();
    inspect(&source, &[], |r, context| {
        // 只测额外adapter准入：原作者不被修改，完整提交仍由公共正门验证。
        let mut changed = r.decoded.clone();
        let wall = FaceId(changed.index["live_pull_step_02_plus_quarter_26"].index);
        let SurfaceGeometry::Plane(plane) = &mut changed.topology.faces[wall.0].surface else {
            unreachable!()
        };
        plane.origin.y += 1.;
        let request = Request {
            source: r.source,
            decoded: &changed,
            prepared: r.prepared,
            extruded: r.extruded,
            selected: r.selected,
            protected: r.protected,
        };
        assert!(matches!(
            prepare(&request, context, -0.25).unwrap(),
            Admission::NotApplied(Reason::ContractNotCovered)
        ));
    });
}

#[test]
fn exact_original_support_end_is_included_and_does_not_keep_a_redundant_layer() {
    let source = source();
    let before = source.clone();
    // -.75恰到旧原Line t=1，而非超域；闭域资格不得被当成unsupported回退。
    let result =
        super::super::super::super::pull_open_shell_face(&source, CAP, -0.75, &mut allocate())
            .unwrap();
    assert_eq!(
        (
            result.source.vertices.len(),
            result.source.edges.len(),
            result.source.faces.len()
        ),
        (38, 63, 26)
    );
    assert_eq!(source, before);
    result.source.to_brep().unwrap();
}
