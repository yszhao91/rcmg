//! 两个独立编辑页面实际调用原Curve；检查输入改变和原始数据不改。
use serde_json::{Value, json};
fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap()).unwrap()
}
#[test]
fn split_and_trim_cover_all_families_with_actual_parameter_changes() {
    for family in [
        "line",
        "circle",
        "circular-arc",
        "parabola",
        "hyperbola",
        "rational-quadratic",
        "ellipse",
        "elliptic-arc",
        "bezier",
        "bspline",
    ] {
        for id in ["curve-split", "curve-trim"] {
            let mut input = json!({"family":family,"origin_m":0.,"scale_m":1.,"first_fraction":0.3,"second_fraction":0.8,"weight":2.,"segments":32,"display_separation":0.4});
            let out = run(id, &input);
            assert_eq!(out["summary"]["source_unchanged"], true);
            assert!(
                out["summary"]["max_sample_error_m"].as_f64().unwrap() < 1e-12,
                "{family}/{id}: {out}"
            );
            assert_eq!(
                out["summary"]["parts"].as_array().unwrap().len(),
                if id == "curve-split" { 2 } else { 1 }
            );
            input["first_fraction"] = json!(0.5);
            let changed = run(id, &input);
            assert_ne!(out["scene"], changed["scene"]);
        }
    }
}
#[test]
fn display_separation_changes_only_plot_not_native_curve_receipts() {
    let mut input = json!({"family":"bspline","origin_m":16777216.,"scale_m":0.125,"first_fraction":0.25,"second_fraction":0.75,"weight":2.,"segments":32,"display_separation":0.4});
    let first = run("curve-split", &input);
    input["display_separation"] = json!(0.);
    let second = run("curve-split", &input);
    assert_ne!(first["scene"], second["scene"]);
    for i in 0..2 {
        assert_eq!(
            first["summary"]["parts"][i]["samples"],
            second["summary"]["parts"][i]["samples"]
        );
    }
}
