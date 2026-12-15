//! 用解析几何独立检查尺寸和方向，测试同一草图的连续编辑。
use rcmg_showcase::{SlotSketch, run_example};
use serde_json::{Value, json};
fn run(id: &str, mut input: Value) -> Value {
    input["method"] = json!("auto");
    input["iterations"] = json!(200);
    let result: Value =
        serde_json::from_str(&run_example(id, &input.to_string()).unwrap()).unwrap();
    let s = &result["summary"];
    assert_eq!(s["converged"], true, "{input}: {s}");
    assert!(s["normalized_residual"].as_f64().unwrap() < 1e-4);
    s["after_parameters"].clone()
}
#[test]
fn sagitta_may_cross_semicircle_without_losing_direction() {
    for c in [0.6, 1., 1.6, 2.] {
        for h in [0.25, 0.37, c * 0.5, 0.96, 1.5] {
            for (bulge, sign) in [("up", 1.), ("down", -1.)] {
                let p = run(
                    "constraint-arc-sagitta-points",
                    json!({"chord_m":c,"sagitta_m":h,"bulge":bulge}),
                );
                let center = p[2][1].as_f64().unwrap();
                let r = c * c / (8. * h) + h / 2.;
                assert!((center - sign * (h - r)).abs() < 1e-4, "{p} {h} {c}");
                assert!(p[2][0].as_f64().unwrap().abs() < 1e-4);
            }
        }
    }
}
#[test]
fn relation_matches_independent_endpoint_distance() {
    for base in [0.6, 1., 1.5] {
        for ratio in [0.5, 1., 1.8, 2.] {
            for offset in [-0.25, 0., 0.5] {
                let p = run(
                    "constraint-distance-relation-points",
                    json!({"base_m":base,"ratio":ratio,"offset_m":offset}),
                );
                let length = |i: usize| {
                    (p[i][0].as_f64().unwrap() - p[i + 1][0].as_f64().unwrap())
                        .hypot(p[i][1].as_f64().unwrap() - p[i + 1][1].as_f64().unwrap())
                };
                assert!((length(0) - ratio * length(2) - offset).abs() < 1e-4);
            }
        }
    }
}
#[test]
fn reused_slot_solver_handles_reversals_and_rejected_input() {
    let mut sketch = SlotSketch::new().unwrap();
    for i in 0..128 {
        let w = if i % 2 == 0 { 0.12 } else { 0.38 };
        let pitch = 0.24 + 0.4 * (i as f64 / 127.);
        let v: Value = serde_json::from_str(&sketch.preview(w, pitch).unwrap()).unwrap();
        assert!((v["width_m"].as_f64().unwrap() - w).abs() < 1e-6);
        assert!((v["pitch_m"].as_f64().unwrap() - pitch).abs() < 1e-6);
        assert_eq!(v["remaining_dof"], 0);
        assert_eq!(v["edges"].as_array().unwrap().len(), 6);
        assert!(sketch.preview(f64::NAN, pitch).is_err());
        assert!(sketch.preview(w, 0.01).is_err());
    }
}
