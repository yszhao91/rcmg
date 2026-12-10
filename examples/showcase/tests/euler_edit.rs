use serde_json::json;
#[test]
fn four_independent_examples_use_real_topology_and_return_explicit_refusals() {
    for (id, mut input) in [
        (
            "topo-delete-leaf",
            json!({"width_m":1.,"height_m":0.5,"max_entries":1000}),
        ),
        (
            "topo-join-faces",
            json!({"width_m":1.,"height_m":1.,"with_hole":true,"max_entries":1000}),
        ),
        (
            "topo-join-edges",
            json!({"width_m":1.,"height_m":1.,"bend_ratio":0.5,"branch":false,"max_entries":1000}),
        ),
        (
            "topo-split-edge",
            json!({"width_m":1.,"height_m":1.,"with_hole":false,"max_entries":1000}),
        ),
    ] {
        let out: serde_json::Value =
            serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap())
                .unwrap();
        assert_eq!(out["summary"]["status"], "committed");
        assert_eq!(out["frames"].as_array().unwrap().len(), 2);
        assert_eq!(
            out["summary"]["before"]["euler"],
            out["summary"]["after"]["euler"]
        );
        input["max_entries"] = json!(0);
        let out: serde_json::Value =
            serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap())
                .unwrap();
        assert_eq!(out["summary"]["status"], "rejected");
        assert_eq!(out["summary"]["error"], "Budget");
        assert_eq!(out["summary"]["source_unchanged"], true);
    }
}
