//! 独立解析结果、几何守恒和失败负控，不用页面截图替代计算验证。
pub use serde_json::{Value, json};
pub fn run(id: &str, input: Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap()).unwrap()
}
pub fn close(actual: &Value, expected: f64, tolerance: f64) {
    assert!(
        (actual.as_f64().unwrap() - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}
pub fn volume(result: &Value) -> f64 {
    result["scene"]["triangles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|triangle| {
            let p = triangle
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    [
                        v[0].as_f64().unwrap(),
                        v[1].as_f64().unwrap(),
                        v[2].as_f64().unwrap(),
                    ]
                })
                .collect::<Vec<_>>();
            (p[0][0] * (p[1][1] * p[2][2] - p[1][2] * p[2][1])
                + p[0][1] * (p[1][2] * p[2][0] - p[1][0] * p[2][2])
                + p[0][2] * (p[1][0] * p[2][1] - p[1][1] * p[2][0]))
                / 6.
        })
        .sum::<f64>()
        .abs()
}
