//! 原生演示独立oracle：真实世界数值与局部显示分开，不以WASM一致代替正确性。
use serde_json::{Value, json};

fn run(family: &str, origin: f64, scale: f64) -> Value {
    let input = json!({"family":family,"origin_m":origin,"scale_m":scale,"fraction":0.5,"weight":2.0,"segments":48});
    serde_json::from_str(
        &rcmg_showcase::run_example("parametric-native", &input.to_string()).unwrap(),
    )
    .unwrap()
}

#[test]
fn every_family_uses_the_same_public_native_data_and_reports_narrowing() {
    for family in [
        "line",
        "circle",
        "circular-arc",
        "parabola",
        "hyperbola",
        "rational-quadratic",
        "ellipse",
        "elliptic-arc",
        "bezier",
        "bspline",
    ] {
        let output = run(family, 16_777_216.0, 0.125);
        assert_eq!(output["summary"]["family"], family);
        assert_eq!(output["summary"]["precision"], "native f64");
        assert_eq!(output["scene"]["dimension"], 2);
        assert!(output["scene"]["lines"].as_array().unwrap().len() >= 2);
        let x = output["summary"]["point_m"][0].as_f64().unwrap();
        assert!(x.is_finite());
        assert!(output["summary"]["f32_comparison"]["valid"].is_boolean());
    }
}

#[test]
fn world_coordinate_loss_is_visible_while_local_display_keeps_the_feature() {
    let output = run("line", 16_777_216.0, 0.125);
    let summary = &output["summary"];
    assert_eq!(summary["point_m"], json!([16_777_216.062_5, 0.0625, 0.0]));
    assert_eq!(summary["first_m_per_parameter"], json!([0.125, 0.125, 0.0]));
    assert_eq!(summary["f32_comparison"]["point_difference_m"][0], -0.0625);
    assert_eq!(
        output["scene"]["lines"][0]["points"][24],
        json!([0.5, 0.5, 0.0])
    );
    assert_eq!(
        run("circle", 16_777_216.0, 0.125)["summary"]["f32_comparison"]["valid"],
        false
    );
}

#[test]
fn rational_native_domain_and_analytic_derivatives_are_exposed() {
    let output = run("bspline", 0.0, 1.0);
    let summary = &output["summary"];
    assert_eq!(summary["native_domain"], json!([2.0, 5.0]));
    assert_eq!(summary["parameter"], 3.5);
    assert_eq!(summary["point_m"][0], 1.0);
    assert!((summary["point_m"][1].as_f64().unwrap() - 4.0 / 3.0).abs() < 2e-15);
    let first = summary["first_m_per_parameter"][0].as_f64().unwrap();
    assert!((first - 4.0 / 9.0).abs() < 1e-14);
    let second = summary["second_m_per_parameter2"][1].as_f64().unwrap();
    assert!((second + 64.0 / 81.0).abs() < 1e-14);
}
