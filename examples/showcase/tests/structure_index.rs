//! 展示目录必须与原登记逐项一致；不把已登记或已实现计成示例通过。
#[test]
fn structure_index_preserves_identity_and_implementation_states() {
    rcmg::architecture::validate_structure_family_catalog().unwrap();
    let value: serde_json::Value =
        serde_json::from_str(&rcmg_showcase::structure_catalog()).unwrap();
    let rows = value["backends"].as_array().unwrap();
    let mut identities = std::collections::BTreeSet::new();
    for row in rows {
        assert!(identities.insert((row["owner"].as_str().unwrap(), row["id"].as_str().unwrap())));
        assert!(
            value["families"]
                .as_array()
                .unwrap()
                .iter()
                .any(|family| family["id"] == row["family_id"])
        );
        if row["maturity"] == "Planned" {
            assert!(row["implementation"].is_null());
        }
    }
    assert_eq!(
        value["families"].as_array().unwrap().len(),
        rcmg::architecture::RCMG_STRUCTURE_CATALOG.len()
    );
    assert!(rows.len() > 100);
    let sparse = rows
        .iter()
        .find(|row| row["id"] == "graph.compressed_sparse")
        .unwrap();
    assert!(sparse["implementation"].is_null());
    assert_eq!(sparse["maturity"], "Planned");
    let revision = rows
        .iter()
        .find(|row| row["id"] == "graph.revision_dag")
        .unwrap();
    assert_eq!(revision["implementation"], "rcmg_core::RevisionDag");
    assert!(
        rows.iter()
            .any(|row| row["implementation"] == "rcmg_core::RevisionDerivedCache")
    );
}
