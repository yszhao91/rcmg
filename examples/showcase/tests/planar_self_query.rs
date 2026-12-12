//! 演示必须实际调用Owner；已知三次多项式的两个参数为独立oracle。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, input: &Value) -> Result<Value, String> {
    serde_json::from_str(&run_example(id, &input.to_string())?).map_err(|e| e.to_string())
}

#[test]
fn real_self_demo_keeps_known_branches_world_units_and_author_unchanged() {
    for exponent in [-12, 0, 12] {
        let out = run("planar-self-query", &json!({"scale_exponent":exponent,"tolerance_ratio":1e-5,"end_x_ratio":9,"return_x_ratio":0,"height_ratio":3,"z_slope_ratio":2,"segments":128,"reverse":false,"show_controls":false})).unwrap();
        let s = &out["summary"];
        assert_eq!(s["source_unchanged"], true);
        assert_eq!(s["complete_within_tolerance"], false);
        let hits = s["intersections"].as_array().unwrap();
        assert!(
            hits.iter()
                .any(|h| (h["t1"].as_f64().unwrap() - 0.25).abs() < 1e-4
                    && (h["t2"].as_f64().unwrap() - 0.75).abs() < 1e-4)
        );
        assert!(hits.iter().all(|h| h["point_m"][2] == 0.));
        assert!(
            s["unresolved"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["reason"] == "SelfIntersectionCoverage")
        );
    }
}

#[test]
fn monotone_demo_has_an_owner_proof_and_invalid_debug_input_is_explicit() {
    let mut input = json!({"scale_exponent":0,"tolerance_ratio":1e-5,"end_x_ratio":18,"return_x_ratio":13,"height_ratio":3,"z_slope_ratio":0,"segments":128,"reverse":false,"show_controls":false});
    let s = run("planar-self-query", &input).unwrap()["summary"].clone();
    assert_eq!(s["complete_within_tolerance"], true);
    assert!(s["intersections"].as_array().unwrap().is_empty());
    input["tolerance_ratio"] = json!(0);
    assert!(run("planar-self-query", &input).is_err());
}
