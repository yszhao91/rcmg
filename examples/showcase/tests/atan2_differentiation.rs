//! 真实演示消费者保原AD结果与错误；不是示例内另写一套导数。
use rcmg_showcase::run_example;
use serde_json::{Value, json};

#[test]
fn angle_demo_keeps_scaled_parameter_derivatives_and_world_units_separate() {
    for exponent in [-200.0, 0.0, 200.0] {
        let input = json!({"x":1.0,"y":1.0,"x_exponent":exponent,"y_exponent":exponent,"differentiate":"parameters","order":"second"});
        let out: Value = serde_json::from_str(
            &run_example("atan2-differentiation", &input.to_string()).unwrap(),
        )
        .unwrap();
        let s = &out["summary"];
        assert_eq!(s["accepted"], true);
        assert_eq!(s["gradient_units"], "rad/parameter");
        assert!((s["gradient_yx"][0].as_f64().unwrap() - 0.5).abs() < 2e-15);
        assert!((s["hessian_yx"][0][0].as_f64().unwrap() + 0.5).abs() < 2e-15);
        assert_eq!(out["scene"]["dimension"], 2);
    }
}

#[test]
fn angle_demo_keeps_rejection_and_very_small_world_gradient_visible() {
    let mut input = json!({"x":1.0,"y":1.0,"x_exponent":200.0,"y_exponent":-200.0,"differentiate":"world","order":"first"});
    let out: Value =
        serde_json::from_str(&run_example("atan2-differentiation", &input.to_string()).unwrap())
            .unwrap();
    assert!((out["summary"]["gradient_yx"][0].as_f64().unwrap() / 1e-200 - 1.0).abs() < 2e-15);
    input["x"] = json!(0.0);
    input["y"] = json!(0.0);
    let out: Value =
        serde_json::from_str(&run_example("atan2-differentiation", &input.to_string()).unwrap())
            .unwrap();
    assert_eq!(out["summary"]["accepted"], false);
    assert_eq!(out["summary"]["error_code"], "NonFiniteOutput");
}
