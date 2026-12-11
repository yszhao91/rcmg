//! 真正可编辑的Bezier分段、预算失败与显示策略分别核对。
use serde_json::{Value, json};
fn input() -> Value {
    json!({"family":"bezier","origin_m":0.,"scale_m":1.,"distance_m":0.2,"tolerance_m":0.0001,"weight":2.,"shape_ratio":1.,"max_output_points":16384,"max_evaluations":100000,"max_depth":16,"segments":64,"show_controls":false})
}
fn run(input: &Value) -> Value {
    serde_json::from_str(
        &rcmg_showcase::run_example("cubic-offset-fit", &input.to_string()).unwrap(),
    )
    .unwrap()
}
#[test]
fn all_regular_families_return_native_editable_bezier_data() {
    for family in [
        "line",
        "sloped-line",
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
        let mut args = input();
        args["family"] = json!(family);
        let out = run(&args);
        let s = &out["summary"];
        assert_eq!(s["accepted"], true, "{family}: {s}");
        assert_eq!(s["source_unchanged"], true);
        assert!(s["max_sampled_error_m"].as_f64().unwrap() <= 0.0001);
        for p in s["pieces"].as_array().unwrap() {
            assert_eq!(p["control_points_m"].as_array().unwrap().len(), 4);
        }
    }
}
#[test]
fn budget_failure_remains_visible_and_recoverable_and_display_does_not_change_math() {
    let mut args = input();
    args["max_evaluations"] = json!(4);
    let failed = run(&args);
    assert_eq!(failed["summary"]["accepted"], false);
    assert_eq!(failed["summary"]["error_code"], "EvaluationBudget");
    args["max_evaluations"] = json!(100000);
    let before = run(&args);
    args["show_controls"] = json!(true);
    let after = run(&args);
    assert_eq!(before["summary"]["pieces"], after["summary"]["pieces"]);
    assert_ne!(before["scene"], after["scene"]);
}
