//! 独立直线与圆弧页面必须调用真实原类型，不用显示缩放伪造数值。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&run_example(id, &input.to_string()).unwrap()).unwrap()
}
#[test]
fn line_demo_has_real_tiny_f32_and_large_f64_outputs() {
    for (precision, exponent) in [("f32", -12), ("f64", 100)] {
        let i = json!({"precision":precision,"scale_exponent":exponent,"distance_ratio":0.3,"segments":64,"reverse":false,"angle_degrees":0.,"pick_x_ratio":2.,"pick_y_ratio":0.5});
        let r = run("analytic-line-offset", &i);
        let s = &r["summary"];
        let scale = s["scale_m"].as_f64().unwrap();
        assert_eq!(s["status"], "offset");
        assert_eq!(s["result_kind"], "line");
        assert_eq!(s["source_unchanged"], true);
        let y = s["offset_points_m"][0][1].as_f64().unwrap();
        assert!((y / scale - 0.3).abs() < 1e-6);
        assert!((s["picked_signed_distance_m"].as_f64().unwrap() / scale - 0.5).abs() < 1e-6);
        assert_eq!(s["display_scale_m"], s["scale_m"]);
        assert!((r["scene"]["lines"][1]["points"][0][1].as_f64().unwrap() - 0.3).abs() < 1e-6);
    }
}
#[test]
fn circular_demo_reports_radius_collapse_instead_of_empty_success() {
    let mut i = json!({"precision":"f64","scale_exponent":0,"distance_ratio":1.2,"segments":128,"reverse":false,"clockwise":false,"family":"circle","end_angle_degrees":135.,"pick_x_ratio":1.5,"pick_y_ratio":0.});
    let r = run("analytic-circular-offset", &i);
    assert_eq!(r["summary"]["status"], "rejected");
    assert_eq!(r["summary"]["error"], "InvalidDomain");
    assert!(r["summary"]["offset_points_m"].is_null());
    i["family"] = json!("arc");
    i["clockwise"] = json!(true);
    i["distance_ratio"] = json!(0.3);
    let r = run("analytic-circular-offset", &i);
    let p = &r["summary"]["offset_points_m"][0];
    assert!((p[0].as_f64().unwrap() - 1.3).abs() < 1e-12);
    assert_eq!(r["summary"]["native_domain"], json!([0., 1.]));
}
