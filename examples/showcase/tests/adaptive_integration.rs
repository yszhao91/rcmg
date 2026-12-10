use rcmg_showcase::run_example;
use serde_json::{Value, json};
#[test]
fn budget_failures_are_explicit_demo_states_without_a_fake_numeric_result() {
    for (depth, budget, status) in [
        (20, 10000, "estimated_converged"),
        (0, 10000, "DepthLimit"),
        (20, 2, "EvaluationBudget"),
    ] {
        let v: Value = serde_json::from_str(
            &run_example(
                "adaptive-integration",
                &json!({"a":0.,"b":1.,"epsilon":1e-10,"max_depth":depth,"max_evaluations":budget})
                    .to_string(),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(v["summary"]["termination"], status);
        if status != "estimated_converged" {
            assert!(v["summary"]["value"].is_null());
        } else {
            assert!(v["summary"]["actual_error"].as_f64().unwrap() < 1e-10);
        }
    }
}
