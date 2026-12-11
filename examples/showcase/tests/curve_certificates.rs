//! 真示例消费原证书，显示分开不能修改native区间或假造证书。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&run_example(id, &input.to_string()).unwrap()).unwrap()
}
#[test]
fn coincidence_example_preserves_exact_and_rounded_alias_decisions() {
    let mut input = json!({"kind":"reverse-line","origin_m":0.0,"scale_m":4.0,"second_bend":1.0,"first_fraction":0.125,"last_fraction":0.75,"other_first_fraction":0.875,"other_last_fraction":0.25,"display_separation":0.3,"segments":32});
    let out = run("curve-coincidence-proof", &input);
    assert_eq!(out["summary"]["certificate"], true);
    input["display_separation"] = json!(0.0);
    let zero = run("curve-coincidence-proof", &input);
    assert_eq!(
        out["summary"]["first_samples_m"],
        zero["summary"]["first_samples_m"]
    );
    assert_eq!(
        out["summary"]["other_samples_m"],
        zero["summary"]["other_samples_m"]
    );
    input["kind"] = json!("rounded-alias");
    input["origin_m"] = json!(1e16);
    input["first_fraction"] = json!(f64::from_bits(1));
    input["other_first_fraction"] = json!(1.0);
    let out = run("curve-coincidence-proof", &input);
    assert_eq!(
        out["summary"]["source_range"][0].as_f64().unwrap(),
        f64::from_bits(1)
    );
    assert_eq!(out["summary"]["sampled_endpoints_alias"], true);
    assert_eq!(out["summary"]["decision"], "unresolved");
    input["first_fraction"] = json!(0.0);
    let out = run("curve-coincidence-proof", &input);
    assert_eq!(out["summary"]["certificate"], true);
}
#[test]
fn degeneracy_example_distinguishes_xy_proof_from_world_length_and_unknown() {
    let mut input = json!({"kind":"line","scale_exponent":0.0,"tolerance_ratio":0.25,"first_fraction":0.0,"last_fraction":1.0,"segments":32});
    for exponent in [-200.0, 0.0, 200.0] {
        input["scale_exponent"] = json!(exponent);
        let out = run("curve-planar-degeneracy", &input);
        assert_eq!(out["summary"]["certificate"], false);
    }
    input["kind"] = json!("vertical-nurbs");
    let out = run("curve-planar-degeneracy", &input);
    assert_eq!(out["summary"]["certificate"], true);
    assert_eq!(out["summary"]["source_range"], json!([2.0, 5.0]));
    input["kind"] = json!("closed-bezier");
    let out = run("curve-planar-degeneracy", &input);
    assert_eq!(out["summary"]["decision"], "unresolved");
    input["kind"] = json!("held-arc");
    input["last_fraction"] = json!(f64::EPSILON / 2.0);
    let out = run("curve-planar-degeneracy", &input);
    assert_eq!(out["summary"]["certificate"], true);
}
