//! 独立已知交点/三根多项式与原生未认证回执；不是JS重写几何内核。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, input: Value) -> Value {
    serde_json::from_str(&run_example(id, &input.to_string()).unwrap()).unwrap()
}
#[test]
fn line_demo_preserves_tiny_author_scale_and_explicit_overlap() {
    let mut input = json!({"scale_exponent":-12,"tolerance_ratio":1e-5,"angle_degrees":90.,"offset_x_ratio":0.,"offset_y_ratio":0.,"z_offset_ratio":3.,"reverse":false,"segments":64});
    let out = run("planar-line-query", input.clone());
    let s = &out["summary"];
    assert_eq!(s["complete_within_tolerance"], true);
    assert_eq!(s["intersections"].as_array().unwrap().len(), 1);
    assert!(s["scale_m"].as_f64().unwrap() < 1e-11);
    assert_eq!(s["source_unchanged"], true);
    assert_eq!(s["intersections"][0]["t1"], 0.5);
    assert_eq!(s["intersections"][0]["t2"], 0.5);
    input["angle_degrees"] = json!(0.);
    input["offset_x_ratio"] = json!(0.5);
    input["z_offset_ratio"] = json!(0.);
    let out = run("planar-line-query", input);
    assert_eq!(out["summary"]["complete_within_tolerance"], false);
    assert_eq!(out["summary"]["intersections"].as_array().unwrap().len(), 2);
    assert_eq!(out["summary"]["intersections"][0]["kind"], "Overlap");
}
#[test]
fn bezier_demo_keeps_three_roots_and_does_not_call_an_empty_candidate_complete() {
    let mut input = json!({"scale_exponent":0,"tolerance_ratio":1e-5,"bend_ratio":4.,"cut_x_ratio":0.,"z_offset_ratio":10.,"reverse":false,"segments":128});
    let out = run("planar-bezier-query", input.clone());
    let s = &out["summary"];
    let hits = s["intersections"].as_array().unwrap();
    assert_eq!(hits.len(), 3, "{s}");
    let d = (1. - 8. / 26_f64).sqrt();
    for (hit, expected) in hits.iter().zip([(1. - d) * 0.5, 0.5, (1. + d) * 0.5]) {
        assert!((hit["t1"].as_f64().unwrap() - expected).abs() < 1e-4);
    }
    assert_eq!(s["complete_within_tolerance"], false);
    assert_eq!(s["unresolved"][0]["ranges"], json!([[0., 1.], [0., 1.]]));
    input["cut_x_ratio"] = json!(1.5);
    let out = run("planar-bezier-query", input);
    assert!(
        out["summary"]["intersections"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(out["summary"]["complete_within_tolerance"], false);
}
