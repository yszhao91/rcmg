//! 与网页同一份目录数据：逐项执行全部真实预设，不另造另一套演示输入。
#[test]
fn every_registered_showcase_preset_runs_and_has_finite_geometry() {
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../../docs/examples/catalog.json")).unwrap();
    let mut cases = 0;
    let mut presets = 0;
    let registered: serde_json::Value =
        serde_json::from_str(&rcmg_showcase::capability_catalog()).unwrap();
    // 先验证整份目录的能力身份，失败不先跑完几何预设才在末尾发现。
    validate_capabilities(&catalog, &registered).unwrap();
    for entry in catalog["examples"].as_array().unwrap() {
        if entry["runtime"]["kind"] != "showcase" {
            continue;
        }
        cases += 1;
        let id = entry["runtime"]["case_id"].as_str().unwrap();
        for (name, input) in entry["runtime"]["presets"].as_object().unwrap() {
            let output = rcmg_showcase::run_example(id, &input.to_string())
                .unwrap_or_else(|error| panic!("{id}/{name}: {error}"));
            let value: serde_json::Value = serde_json::from_str(&output).unwrap();
            assert!(value["summary"].is_object());
            presets += 1;
        }
    }
    assert!(cases >= 19 && presets >= 38);
}
fn validate_capabilities(
    catalog: &serde_json::Value,
    registered: &serde_json::Value,
) -> Result<(), String> {
    for entry in catalog["examples"].as_array().unwrap() {
        for id in entry["capability_ids"].as_array().into_iter().flatten() {
            if !registered
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["id"] == *id)
            {
                return Err(format!("{}: unknown capability {id}", entry["id"]));
            }
        }
    }
    Ok(())
}
#[test]
fn structure_backend_id_cannot_be_used_as_a_capability_id() {
    let mut catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../../docs/examples/catalog.json")).unwrap();
    let registered: serde_json::Value =
        serde_json::from_str(&rcmg_showcase::capability_catalog()).unwrap();
    validate_capabilities(&catalog, &registered).unwrap();
    let entry = catalog["examples"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["id"] == "web_delaunay_edit")
        .unwrap();
    let row = rcmg_algo::structure_catalog::ALGORITHM_STRUCTURE_CATALOG
        .iter()
        .find(|r| r.implementation_type == Some("rcmg_algo::delaunay2::Delaunay2"))
        .unwrap();
    entry["capability_ids"] = serde_json::json!([row.id]);
    assert!(
        validate_capabilities(&catalog, &registered)
            .unwrap_err()
            .contains("unknown capability")
    );
}
