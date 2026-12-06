//! 测量量与数学关系为独立oracle；显示不替算法修正结果。
use serde_json::{Value, json};

fn run(precision: &str, scale_m: f64) -> Value {
    serde_json::from_str(
        &rcmg_showcase::run_example(
            "analytic-precision",
            &json!({"precision":precision,"scale_m":scale_m}).to_string(),
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn f64_multiscale_receipts_obey_geometric_and_angular_identities() {
    for scale_m in [1e-6_f64, 1.0, 1000.0] {
        let output = run("f64", scale_m);
        let summary = &output["summary"];
        let radius = summary["radius_m"].as_f64().unwrap();
        assert_eq!(summary["constants"]["pi"], json!(core::f64::consts::PI));
        for key in ["circle_gap_m", "ellipse_gap_m"] {
            assert!(summary[key].as_f64().unwrap() <= scale_m * 64.0 * f64::EPSILON);
        }
        let area = summary["sphere_area_m2"].as_f64().unwrap();
        let volume = summary["sphere_volume_m3"].as_f64().unwrap();
        assert!((area / (4.0 * core::f64::consts::PI * radius * radius) - 1.0).abs() < 1e-14);
        assert!((3.0 * volume / (area * radius) - 1.0).abs() < 1e-14);
        for key in [
            "direction2_parallel",
            "direction2_perpendicular",
            "direction3_parallel",
            "direction3_perpendicular",
            "axis_parallel",
            "axis_perpendicular",
        ] {
            assert_eq!(summary[key], true, "{key}");
        }
        assert_eq!(output["scene"]["lines"].as_array().unwrap().len(), 2);
    }
}

#[test]
fn f32_backend_and_invalid_input_are_explicit() {
    let output = run("f32", 1.0);
    assert_eq!(
        output["summary"]["constants"]["pi"],
        json!(f64::from(core::f32::consts::PI))
    );
    for input in [
        json!({"precision":"f16","scale_m":1}),
        json!({"precision":"f64","scale_m":0}),
        json!({"precision":"f32","scale_m":1e100}),
        json!({"precision":"f64","scale_m":1,"wrong_unit_cm":true}),
    ] {
        assert!(rcmg_showcase::run_example("analytic-precision", &input.to_string()).is_err());
    }
}

#[test]
fn decimal_f64_input_keeps_its_native_bits_through_json() {
    // 实际随机种子4294967295曾在此合法十进制输入损失一个ULP。
    let source = r#"{"precision":"f64","scale_m":1.3947182819406927e-5}"#;
    let output: Value =
        serde_json::from_str(&rcmg_showcase::run_example("analytic-precision", source).unwrap())
            .unwrap();
    assert_eq!(
        output["summary"]["scale_m"].as_f64().unwrap().to_bits(),
        1.3947182819406927e-5_f64.to_bits()
    );
}
