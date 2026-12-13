//! 复杂模型暴露的真实公共消费者回归；不复制建模或布尔实现。
use rcmg_showcase::run_example;
use serde_json::{Value, json};

#[test]
fn machined_hollow_housing_can_be_cut_intersected_and_united_without_losing_holes() {
    let nominal = 4. * 3. * 1.5
        - (4. - 0.4) * (3. - 0.4) * (1.5 - 0.2)
        - 8. * core::f64::consts::PI * 0.15_f64.powi(2) * 0.2;
    for finish in ["none", "intersection", "difference", "union"] {
        let input = json!({"scale":1.,"wall_m":0.2,"radius_m":0.15,"rows":2,"columns":3,"side_ports":true,"finish":finish});
        let output: Value = serde_json::from_str(
            &run_example("boolean-housing", &input.to_string()).expect("合法复合壳体运算不能拒绝"),
        )
        .unwrap();
        let last = &output["summary"]["final"];
        let expected = match finish {
            "union" => nominal * 0.5 + 2.4 * 3.4 * 1.9,
            "none" => nominal,
            _ => nominal * 0.5,
        };
        assert_eq!(last["solids"], 1);
        assert_eq!(last["audit_present"], true);
        assert_eq!(
            last["face_sources"].as_array().unwrap().len(),
            last["faces"].as_u64().unwrap() as usize
        );
        assert!(
            last["face_sources"]
                .as_array()
                .unwrap()
                .iter()
                .all(|v| !v.as_array().unwrap().is_empty())
        );
        let chord = last["mass_chord_tolerance_m"].as_f64().unwrap();
        let budget =
            18. * 64. * f32::EPSILON as f64 + 8. * 2. * core::f64::consts::PI * 0.15 * chord * 0.2;
        assert!(
            (last["volume_m3"].as_f64().unwrap() - expected).abs() < budget,
            "{finish}: {last}"
        );
        assert!((last["analytic_volume_m3"].as_f64().unwrap() - expected).abs() < 2e-5);
        assert_eq!(output["summary"]["floor_holes"], 6);
        assert!(output["frames"].as_array().unwrap().len() >= 9);
    }
}

#[test]
fn malformed_finish_is_rejected_before_constructing_any_geometry() {
    // 故意省略尺寸：若未在准入处拒绝finish，错误会落到后面的尺寸读取。
    for finish in [json!(42), json!("unsupported")] {
        let error =
            run_example("boolean-housing", &json!({"finish":finish}).to_string()).unwrap_err();
        assert!(error.contains("finish"), "{error}");
    }
}
