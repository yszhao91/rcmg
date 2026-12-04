//! 独立尺寸与局部区域的不变性；以解析坐标验收，而非截图或收敛标志。
use serde_json::{Value, json};
fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap()).unwrap()
}
#[test]
fn rectangle_dimensions_vary_independently_and_labels_measure_the_actual_result() {
    for (width, height) in [(0.6, 3.5), (3.6, 0.8), (7.5, 6.5)] {
        let input = json!({"scale":1,"perturbation":0.15,"iterations":200,"method":"auto",
            "target_width_m":width,"target_height_m":height});
        let result = run("constraint-system-rectangle", &input);
        let p = &result["summary"]["after_parameters"];
        for (i, expected) in [
            [0., 0., 0.],
            [width, 0., 0.],
            [width, height, 0.],
            [0., height, 0.],
        ]
        .iter()
        .enumerate()
        {
            for axis in 0..3 {
                assert!((p[i][axis].as_f64().unwrap() - expected[axis]).abs() < 1e-4);
            }
        }
        assert_eq!(result["summary"]["converged"], true);
        assert_eq!(result["scene"]["labels"].as_array().unwrap().len(), 6);
        let mut local_input = input.clone();
        local_input["affected_entities"] = json!([1]);
        let local = run("constraint-system-local-region", &local_input);
        let s = &local["summary"];
        assert_eq!(
            &s["before_parameters"].as_array().unwrap()[4..],
            &s["after_parameters"].as_array().unwrap()[4..]
        );
    }
}
#[test]
fn invalid_dimensional_inputs_are_rejected_explicitly() {
    for invalid in [0., -1., 8.1] {
        let input = json!({"scale":1,"perturbation":0.1,"iterations":200,"target_width_m":invalid});
        assert!(
            rcmg_showcase::run_example("constraint-system-rectangle", &input.to_string()).is_err()
        );
    }
}

#[test]
fn integration_shows_actual_subdivisions_and_algorithm_error() {
    let a = run("integration", &json!({"a":0,"b":1,"intervals":2}));
    let b = run("integration", &json!({"a":0,"b":1,"intervals":4}));
    let error = |v: &Value| v["summary"]["trapezoid_error"].as_f64().unwrap();
    assert!((error(&a) - 4. * error(&b)).abs() < 1e-12);
    assert!(a["summary"]["simpson_error"].as_f64().unwrap() < 1e-12);
    assert_eq!(a["scene"]["triangles"].as_array().unwrap().len(), 4);
    assert_eq!(b["scene"]["triangles"].as_array().unwrap().len(), 8);
    assert_eq!(a["scene"]["dimension"], 2);
}
