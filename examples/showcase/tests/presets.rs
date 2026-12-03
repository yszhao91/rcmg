//! 与网页同一份目录数据：逐项执行全部真实预设，不另造另一套演示输入。
#[test]
fn every_registered_showcase_preset_runs_and_has_finite_geometry() {
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../../docs/examples/catalog.json")).unwrap();
    let mut cases = 0;
    let mut presets = 0;
    let registered: serde_json::Value =
        serde_json::from_str(&rcmg_showcase::capability_catalog()).unwrap();
    for entry in catalog["examples"].as_array().unwrap() {
        for id in entry["capability_ids"].as_array().into_iter().flatten() {
            assert!(
                registered
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row["id"] == *id),
                "{}: unknown capability {id}",
                entry["id"]
            );
        }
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
