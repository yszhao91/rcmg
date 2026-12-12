//! 两个能力页实际消费Owner；无界集合不能伪装成离散空集。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, v: &Value) -> Result<Value, String> {
    serde_json::from_str(&run_example(id, &v.to_string())?).map_err(|e| e.to_string())
}
#[test]
fn whole_line_overlap_is_visible_continuous_material_not_empty_result() {
    let input = json!({"first_domain":"infinite","second_domain":"infinite","angle_degrees":0,"origin_x_ratio":0.5,"origin_y_ratio":0,"scale_exponent":0,"tolerance_ratio":1e-5});
    let out = run("linear-domains", &input).unwrap();
    let s = &out["summary"];
    assert_eq!(s["relation"], "overlap");
    assert_eq!(s["boundaries_first_parameter"], json!([null, null]));
    assert_eq!(s["complete_relation"], true);
    assert!(
        out["scene"]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["color"] == "#d56b19" && p["points"].as_array().unwrap().len() == 2)
    );
}
#[test]
fn curve_domain_switch_and_true_tiny_scale_keep_author_parameters() {
    for scale in [-12, 0, 12] {
        let mut input = json!({"domain":"infinite","family":"bezier","line_height_ratio":0,"origin_x_ratio":0,"scale_exponent":scale,"tolerance_ratio":1e-5,"segments":128});
        let out = run("curve-linear-query", &input).unwrap();
        assert_eq!(out["summary"]["intersections"].as_array().unwrap().len(), 2);
        assert_eq!(out["summary"]["complete_within_tolerance"], false);
        input["domain"] = json!("ray");
        let ray = run("curve-linear-query", &input).unwrap();
        assert_eq!(ray["summary"]["intersections"].as_array().unwrap().len(), 1);
        input["line_height_ratio"] = json!(2);
        let empty = run("curve-linear-query", &input).unwrap();
        assert!(
            empty["summary"]["intersections"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert_eq!(empty["summary"]["complete_within_tolerance"], false);
    }
}
#[test]
fn demo_invalid_domain_and_tolerance_are_expected_input_rejections() {
    let mut input = json!({"domain":"bogus","family":"bezier","line_height_ratio":0,"origin_x_ratio":0,"scale_exponent":0,"tolerance_ratio":1e-5,"segments":128});
    assert!(run("curve-linear-query", &input).is_err());
    input["domain"] = json!("ray");
    input["tolerance_ratio"] = json!(0);
    assert!(run("curve-linear-query", &input).is_err());
}
