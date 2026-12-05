//! 示例真实JSON入口保留f64回执、空集语义和失败，不以渲染坐标代替计算坐标。
use serde_json::{Value, json};

fn run(input: Value) -> Value {
    serde_json::from_str(
        &rcmg_showcase::run_example("segment-distance-2d", &input.to_string()).unwrap(),
    )
    .unwrap()
}

#[test]
fn survey_uses_original_f64_while_only_plot_is_rebased() {
    let origin = 1e8_f64;
    let x = origin + 0.0001;
    let result =
        run(json!({"segments_m":[[origin,0,origin,2]],"queries_m":[[x,0.7]],"leaf_capacity":1}));
    assert_eq!(result["summary"]["display_origin_m"], json!([origin, 0.]));
    assert_eq!(
        result["summary"]["distances_squared_m2"][0]
            .as_f64()
            .unwrap(),
        (x - origin).powi(2)
    );
    assert!(
        result["summary"]["distances_squared_m2"][0]
            .as_f64()
            .unwrap()
            > 0.
    );
}

#[test]
fn empty_and_degenerate_inputs_have_distinct_receipts() {
    assert_eq!(
        run(json!({"segments_m":[],"queries_m":[[0,0]]}))["summary"]["distances_squared_m2"],
        json!([null])
    );
    let input = json!({"segments_m":[[0,0,0.0001,0]],"queries_m":[[0.0001,0]]});
    assert_eq!(
        run(input.clone())["summary"]["distances_squared_m2"],
        json!([0.])
    );
    let mut legacy = input;
    legacy["degenerate_length_squared_m2"] = json!(f32::EPSILON);
    assert!(
        run(legacy)["summary"]["distances_squared_m2"][0]
            .as_f64()
            .unwrap()
            > 0.
    );
    for bad in [
        json!({"segments_m":[],"queries_m":[],"leaf_capacity":0}),
        json!({"segments_m":[],"queries_m":[],"degenerate_length_squared_m2":-1}),
    ] {
        assert!(rcmg_showcase::run_example("segment-distance-2d", &bad.to_string()).is_err());
    }
}
