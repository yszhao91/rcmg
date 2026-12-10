//! 派生图编辑必须具有唯一Owner，稠密重映射不得冒充稳定作者身份。
#![cfg(feature = "algorithm")]
use rcmg_core::{LeafBackendMaturity, StructureCapability, StructureUpdateModel};
use rcmg_topo::TOPOLOGY_STRUCTURE_CATALOG;
#[test]
fn derived_brep_is_registered_without_claiming_stable_identity() {
    let rows = TOPOLOGY_STRUCTURE_CATALOG
        .iter()
        .filter(|d| d.implementation_type == Some("rcmg_topo::BRep"))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 1);
    let row = rows[0];
    assert_eq!(row.family_id, "topology.brep_adjacency");
    assert_eq!(row.maturity, LeafBackendMaturity::Experimental);
    assert_eq!(row.update_model, StructureUpdateModel::Transactional);
    assert!(
        !row.capabilities
            .contains(&StructureCapability::StableIdentity)
    );
}
#[test]
fn original_cross_owner_structure_audit_accepts_the_new_original_type() {
    rcmg::architecture::validate_rcmg_structure_catalogs().unwrap();
}
