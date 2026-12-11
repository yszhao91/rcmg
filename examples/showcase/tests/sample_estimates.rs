use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, input: Value) -> Value {
    serde_json::from_str(&run_example(id, &input.to_string()).unwrap()).unwrap()
}
#[test]
fn author_samples_use_the_original_integral_and_pi_owners() {
    let s = run(
        "sampled-integral",
        json!({"a":0,"b":1,"function":"square","samples":[[0.1,0],[0.3,0],[0.5,0],[0.7,0],[0.9,0]],"max_samples":5,"cancel_after":5}),
    );
    assert!((s["summary"]["value"].as_f64().unwrap() - 0.33).abs() < 1e-14);
    assert_eq!(s["summary"]["callback_invocations"], 5);
    let s = run(
        "pi-estimate",
        json!({"samples":[[0.5,0.5],[0.1,0.1],[0.9,0.9],[0.2,0.8]],"max_samples":4,"cancel_after":4}),
    );
    assert_eq!(s["summary"]["value"], 3.);
}
#[test]
fn budget_cancel_and_invalid_samples_are_not_successful_numbers() {
    let mut v = json!({"a":0,"b":1,"function":"square","count":8,"seed":0,"max_samples":8,"cancel_after":2});
    let s = run("sampled-integral", v.clone());
    assert_eq!(s["summary"]["value"], Value::Null);
    assert_eq!(s["summary"]["error_reason"], "Function(\"Cancelled\")");
    assert_eq!(s["summary"]["callback_invocations"], 3);
    v["max_samples"] = json!(2);
    let s = run("sampled-integral", v);
    assert_eq!(s["summary"]["callback_invocations"], 0);
    let s = run(
        "pi-estimate",
        json!({"samples":[[1.2,0]],"max_samples":1,"cancel_after":1}),
    );
    assert_eq!(s["summary"]["error_reason"], "InvalidSample { index: 0 }");
    assert_eq!(s["summary"]["value"], Value::Null);
}
