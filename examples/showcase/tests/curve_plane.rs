//! 演示直连Owner；同侧穿越、非单位域与预算恢复必须出现在原始结果中。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn input() -> Value {
    json!({"family":"bezier","scale_exponent":0.,"plane_height_ratio":0.,"tolerance_ratio":1e-6,"parameter_resolution":0.,"normal_exponent":0.,"maximum_regions":4096,"maximum_depth":64,"maximum_iterations":32,"segments":64,"provide_bounds":true})
}
fn run(input: &Value) -> Value {
    serde_json::from_str(&run_example("curve-plane-search", &input.to_string()).unwrap()).unwrap()
}
#[test]
fn plane_demo_keeps_two_roots_native_domain_and_tangent() {
    let mut i = input();
    let out = run(&i);
    assert_eq!(out["summary"]["candidate_count"], 2);
    assert_eq!(out["summary"]["complete_within_tolerance"], true);
    i["family"] = json!("nurbs");
    let out = run(&i);
    assert_eq!(out["summary"]["candidate_count"], 2);
    assert_eq!(out["summary"]["source_domain"], json!([2., 5.]));
    i["family"] = json!("tangent");
    let out = run(&i);
    assert_eq!(out["summary"]["candidate_count"], 1);
    assert_eq!(out["summary"]["intersections"][0]["kind"], "Tangent");
}
#[test]
fn plane_demo_preserves_budget_and_missing_bounds_then_recovery() {
    let mut i = input();
    i["maximum_regions"] = json!(1);
    let out = run(&i);
    assert_eq!(out["summary"]["complete_within_tolerance"], false);
    assert!(out["summary"]["unresolved_count"].as_u64().unwrap() > 0);
    i["maximum_regions"] = json!(4096);
    let out = run(&i);
    assert_eq!(out["summary"]["complete_within_tolerance"], true);
    i["provide_bounds"] = json!(false);
    let out = run(&i);
    assert_eq!(out["summary"]["complete_within_tolerance"], false);
    assert_eq!(
        out["summary"]["unresolved"][0]["reason"],
        "MissingConservativeBounds"
    );
}
