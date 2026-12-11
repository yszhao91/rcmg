//! 原裸输入的实际消费者回归；缺省新增控件与显式非法值分开。
use serde_json::{Value, json};
fn run(input: Value) -> Result<Value, String> {
    rcmg_showcase::run_example("integration", &input.to_string())
        .map(|text| serde_json::from_str(&text).unwrap())
}
#[test]
fn original_three_field_input_keeps_square_and_a_finite_budget() {
    let result = run(json!({"a":0,"b":1,"intervals":16})).unwrap();
    assert_eq!(result["summary"]["function"], "square");
    assert_eq!(result["summary"]["max_evaluations"], 8192);
    for method in ["simpson", "gauss5"] {
        assert!((result["summary"][method].as_f64().unwrap() - 1. / 3.).abs() < 1e-12);
    }
}
#[test]
fn explicit_invalid_optional_fields_do_not_silently_take_defaults() {
    for (key, value) in [
        ("function", json!(null)),
        ("function", json!("unknown")),
        ("max_evaluations", json!(null)),
        ("max_evaluations", json!(-1)),
    ] {
        let mut input = json!({"a":0,"b":1,"intervals":16});
        input[key] = value;
        assert!(run(input).is_err());
    }
}
#[test]
fn original_zero_count_rejects_the_two_partitioned_rules_without_panicking() {
    let result = run(json!({"a":0,"b":1,"intervals":0})).unwrap();
    let rules = result["summary"]["rules"].as_array().unwrap();
    assert_eq!(rules[0]["error_reason"], "InvalidInput");
    assert_eq!(rules[1]["error_reason"], "InvalidInput");
    assert_eq!(rules[2]["status"], "evaluated");
}
