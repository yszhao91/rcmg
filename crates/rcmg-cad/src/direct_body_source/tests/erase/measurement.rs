//! C用例的混合根体积oracle：完整作者先过原roots合同，再审核真实Solid闭边界。
use super::*;

pub(super) fn volume(source: &DirectBodySource) -> f64 {
    checked_volume(source).unwrap()
}

fn checked_volume(source: &DirectBodySource) -> Result<f64, DirectBodySourceError> {
    // 不能先提取实体而绕过坏散边/缺失根：同一原解码器完整审查全部作者表和roots。
    let body = source.to_brep()?;
    if body.topology.solids.len() != 1
        || body.roots.iter().any(|root| {
            !matches!(
                root,
                rcmg_topo::ExactTopologyEntity::Solid(0) | rcmg_topo::ExactTopologyEntity::Edge(_)
            )
        })
    {
        return Err(DirectBodySourceError::SurfaceEditScopeUnsupported);
    }
    // 与生产validate::solid_components共用原实体提取Owner；不删除或改写来源的散根。
    let component = crate::exact_solid_extract::extract_brep_solid(&body.topology, 0)
        .ok_or(DirectBodySourceError::InvalidSolid)?;
    let report = crate::audit_exact_solid(
        &component.topology,
        crate::ExactSolidAuditOptions::for_feature_result(&component.topology),
    );
    if !report.is_valid() {
        return Err(DirectBodySourceError::InvalidSolid);
    }
    report
        .mass_properties
        .map(|properties| properties.volume)
        .ok_or(DirectBodySourceError::InvalidSolid)
}

#[test]
fn mixed_root_volume_keeps_complete_source_validation_and_strict_solid_audit_separate() {
    let mut allocate = allocator();
    let (base, face) = unit(&mut allocate);
    let first = draw(&base, &face, RING[0], RING[1], &mut allocate);
    let source = first.source;
    let before = source.clone();
    let body = source.to_brep().unwrap();
    assert_eq!(body.roots.len(), 2);
    assert!(
        body.roots
            .contains(&rcmg_topo::ExactTopologyEntity::Solid(0))
    );
    assert!(
        body.roots
            .iter()
            .any(|root| matches!(root, rcmg_topo::ExactTopologyEntity::Edge(_)))
    );
    // 闭合实体整体审核的reject_orphans=true不接收独立Edge根；不能拿它误判作者坏了。
    let closed_only = crate::audit_exact_solid(
        &body.topology,
        crate::ExactSolidAuditOptions::for_feature_result(&body.topology),
    );
    assert!(closed_only.issues.iter().any(|issue| matches!(
        issue,
        crate::ExactSolidAuditIssue::TopologyErrors { count: 1 }
    )));
    near(checked_volume(&source).unwrap(), 1.);
    let mut omitted = source.clone();
    omitted
        .roots
        .as_mut()
        .unwrap()
        .retain(|root| root.kind != DirectBodyElementKind::Edge);
    assert!(matches!(
        checked_volume(&omitted),
        Err(DirectBodySourceError::Roots(
            rcmg_topo::exact_validation::ExactBRepRootError::MissingRoot(
                rcmg_topo::ExactTopologyEntity::Edge(_)
            )
        ))
    ));
    let mut invalid = source.clone();
    invalid
        .edges
        .iter_mut()
        .find(|edge| edge.id == first.inserted_edges[0])
        .unwrap()
        .end_vertex = String::from("missing-retained-edge-vertex");
    assert!(matches!(
        checked_volume(&invalid),
        Err(DirectBodySourceError::MissingReference(_))
    ));
    assert_eq!(source, before);
}
