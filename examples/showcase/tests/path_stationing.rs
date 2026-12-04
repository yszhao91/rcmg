//! 独立3-4-5解析路径校验；同时检查JSON边界没有把f64坐标窄化为f32。
use serde_json::{Value, json};

fn run(input: Value) -> Value {
    serde_json::from_str(
        &rcmg_showcase::run_example("polyline-stationing", &input.to_string()).unwrap(),
    )
    .unwrap()
}

#[test]
fn spatial_path_keeps_original_bend_stations_and_slice_provenance() {
    let result = run(json!({
        "points_m": [0.,0.,0., 0.,3.,4., 12.,3.,4.],
        "start_m": 2.5, "end_m": 11., "segments": 17
    }));
    let summary = &result["summary"];
    assert_eq!(summary["total_length_m"], 17.);
    assert_eq!(summary["stations_m"], json!([0., 5., 17.]));
    let slice = summary["slice"].as_array().unwrap();
    assert_eq!(slice.len(), 3);
    assert_eq!(slice[0]["position_m"], json!([0., 1.5, 2.]));
    assert_eq!(slice[1]["position_m"], json!([0., 3., 4.]));
    assert_eq!(slice[2]["position_m"], json!([6., 3., 4.]));
    assert_eq!(slice[2]["distance_m"], 11.);
    assert_eq!(slice[2]["segment"], 1);
    assert_eq!(slice[2]["parameter"], 0.5);
    assert_eq!(summary["sampled_distances_m"].as_array().unwrap().len(), 18);
}

#[test]
fn double_coordinates_survive_json_and_invalid_ranges_fail_explicitly() {
    let mut input = json!({
        "points_m": [1e5,0.,0., 1e5+0.0009765625,0.,0.],
        "start_m": 0.000244140625, "end_m": 0.000732421875, "segments": 4
    });
    let result = run(input.clone());
    assert_eq!(
        result["summary"]["slice"][0]["position_m"][0],
        1e5 + 0.000244140625
    );
    input["start_m"] = json!(0.9);
    assert!(rcmg_showcase::run_example("polyline-stationing", &input.to_string()).is_err());
    input["points_m"] = json!([0., 0., 0., 0., 0., 0.]);
    assert!(rcmg_showcase::run_example("polyline-stationing", &input.to_string()).is_err());
}
