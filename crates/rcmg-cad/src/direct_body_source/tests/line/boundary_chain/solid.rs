//! 真实Solid共享外边出现的切分；面、壳、闭合体和全局质量审核共用原公共链。
use super::*;

#[test]
fn boundary_chain_on_solid_updates_all_shared_edge_occurrences_without_opening_shell() {
    let mut allocate = allocator();
    let (before, face) = unit(&mut allocate);
    let first = draw(&before, &face, [0., 0.5], [0.5, 0.5], &mut allocate);
    assert_eq!(
        (
            first.source.vertices.len(),
            first.source.edges.len(),
            first.source.faces.len()
        ),
        (10, 14, 6)
    );
    old_vertices(&before, &first.source);
    first
        .source
        .check_planar_face_line_context(&face, Default::default())
        .unwrap();
    let second = draw(&first.source, &face, [0.5, 0.5], [1., 0.5], &mut allocate);
    assert_eq!(
        (
            second.source.vertices.len(),
            second.source.edges.len(),
            second.source.faces.len()
        ),
        (11, 16, 7)
    );
    old_vertices(&first.source, &second.source);
    assert_eq!(second.source.solids, before.solids);
    assert_eq!(second.source.shells.len(), 1);
    assert!(second.source.shells[0].closed);
    for original in before.faces.iter().filter(|f| f.id != face) {
        assert_eq!(
            second.source.faces.iter().find(|f| f.id == original.id),
            Some(original)
        );
    }
    let topology = second.source.to_brep().unwrap().topology;
    let audit = crate::audit_exact_solid(
        &topology,
        crate::ExactSolidAuditOptions::for_feature_result(&topology),
    );
    assert!(audit.is_valid(), "{:?}", audit.issues);
    scalar_close(audit.mass_properties.unwrap().volume, 1.);
}
