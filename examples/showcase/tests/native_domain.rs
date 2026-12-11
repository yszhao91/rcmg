//! 原生域图保留实际值/原Owner界与周期终点，不用显示归一化掩盖差错。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(i: &Value) -> Value {
    serde_json::from_str(&run_example("native-domain-mapping", &i.to_string()).unwrap()).unwrap()
}
#[test]
fn native_domain_demo_keeps_both_precisions_and_has_real_bounds() {
    for (precision, exponent) in [("f32", 8), ("f64", 16)] {
        let i = json!({"precision":precision,"start_exponent":exponent,"native_parameter":4.,"last_x_m":6.,"closed":true,"segments":64});
        let r = run(&i);
        let s = &r["summary"];
        assert!((s["point_x_m"].as_f64().unwrap() - 5.4).abs() < 1e-6);
        assert_eq!(s["actual_native_parameter"], 4.);
        assert!(s["window_bounds_m"].is_object());
        assert_eq!(s["source_unchanged"], true);
    }
}
#[test]
fn seam_is_explicit_and_graph_does_not_draw_a_false_continuous_drop() {
    let mut i = json!({"precision":"f64","start_exponent":16,"native_parameter":5.,"last_x_m":6.,"closed":true,"segments":64});
    let r = run(&i);
    assert_eq!(r["summary"]["point_x_m"], 0.);
    let orange = &r["scene"]["lines"][1]["points"];
    assert!(
        orange
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p[0].as_f64().unwrap() < 5.)
    );
    i["closed"] = json!(false);
    assert_eq!(run(&i)["summary"]["point_x_m"], 6.);
}
