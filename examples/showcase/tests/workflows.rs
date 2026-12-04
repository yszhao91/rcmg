//! 综合工作流使用独立解析几何/质量关系校验，不能仅凭converged与截图通过。
use serde_json::{Value, json};
fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap()).unwrap()
}
#[test]
fn driven_four_bar_preserves_hard_lengths_and_both_ground_anchors() {
    for angle in [0.35_f64, 0.8, 1.25] {
        let input = json!({"scale":1,"perturbation":0.08,"iterations":200,"method":"auto",
            "drive_angle_rad":angle,"coupler_ratio":3});
        let result = run("constraint-system-four-bar", &input);
        assert_eq!(result["summary"]["converged"], true, "{result}");
        let p: Vec<Vec<f64>> =
            serde_json::from_value(result["summary"]["after_parameters"].clone()).unwrap();
        let distance = |a: usize, b: usize| {
            p[a].iter()
                .zip(&p[b])
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                .sqrt()
        };
        for (a, b, length) in [(0, 2, 2.), (2, 3, 3.), (3, 1, 2.)] {
            assert!((distance(a, b) - length).abs() < 1e-4);
        }
        assert_eq!(p[0], [0., 0., 0.]);
        assert_eq!(p[1], [4., 0., 0.]);
        assert!((p[2][0] - 2. * angle.cos()).abs() < 1e-4);
        assert!((p[2][1] - 2. * angle.sin()).abs() < 1e-4);
    }
}
#[test]
fn constrained_slotted_plate_preserves_border_and_has_the_analytic_material_volume() {
    for slots in [1, 3, 4] {
        let input = json!({"width_m":0.8,"height_m":0.5,"thickness_m":0.02,"slot_count":slots,
            "border_fraction":0.1,"slot_width_fraction":0.06});
        let r = run("project-parametric-plate", &input);
        let final_step = r["summary"]["steps"].as_array().unwrap().last().unwrap();
        let expected = 0.8 * 0.5 * 0.02 - slots as f64 * (0.8 * 0.06) * (0.5 * 0.8) * 0.02;
        assert!(
            (final_step["volume_m3"].as_f64().unwrap() - expected).abs() < 1e-7,
            "{r}"
        );
        assert_eq!(final_step["solids"], 1);
        assert_eq!(final_step["shells"], 1);
        assert_eq!(r["frames"].as_array().unwrap().len(), 3 + slots);
        assert_eq!(r["summary"]["sketch"]["converged"], true);
    }
}
