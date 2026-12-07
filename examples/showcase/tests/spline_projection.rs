//! 真实公开演示链，未夹持直线使用独立解析位置检查，不只读取converged。
use serde_json::{Value, json};

#[test]
fn open_spline_demo_preserves_fixed_curve_and_native_parameter_while_solving_point() {
    for scale in [0.5, 2.0] {
        for fraction in [0.0, 0.25, 0.75, 1.0] {
            let input = json!({"scale":scale,"perturbation":0.15,"angle":0.8,
                "iterations":200,"method":"auto","curve":"bspline-open","fraction":fraction});
            let output: Value = serde_json::from_str(
                &rcmg_showcase::run_example("constraint-point-on-curve", &input.to_string())
                    .unwrap(),
            )
            .unwrap();
            let result = &output["summary"];
            assert_eq!(result["converged"], true);
            assert!(result["normalized_residual"].as_f64().unwrap() < 1.0e-4);
            for fixed in [0, 1] {
                assert_eq!(
                    result["before_parameters"][fixed],
                    result["after_parameters"][fixed]
                );
            }
            let state = &result["after_parameters"];
            let point: Vec<f64> = serde_json::from_value(state[2].clone()).unwrap();
            assert!((point[0] - (-1.0 + 2.0 * fraction) * scale).abs() < 8.0e-5);
            assert!(point[1].abs() < 8.0e-5 && point[2].abs() < 8.0e-5);
            assert!((state[1][0].as_f64().unwrap() - (1.0 + 3.0 * fraction)).abs() < 1.0e-7);
            assert_eq!(output["scene"]["dimension"], 2);
            assert_eq!(output["frames"].as_array().unwrap().len(), 2);
        }
    }
}

#[test]
fn fraction_outside_native_interval_mapping_is_an_explicit_input_error() {
    for fraction in [-0.001, 1.001] {
        let input = json!({"scale":1,"perturbation":0.15,"angle":0.8,"iterations":200,
            "curve":"bspline-open","fraction":fraction});
        let error = rcmg_showcase::run_example("constraint-point-on-curve", &input.to_string())
            .unwrap_err();
        assert!(error.contains("fraction"), "{error}");
    }
    for mode in [json!("unsupported"), json!(true)] {
        let input = json!({"scale":1,"perturbation":0.15,"angle":0.8,"iterations":200,
            "curve":"bspline-open","solve_for":mode});
        let error = rcmg_showcase::run_example("constraint-point-on-curve", &input.to_string())
            .unwrap_err();
        assert!(error.contains("solve_for"), "{error}");
    }
}

#[test]
fn inverse_spline_parameters_use_real_sparse_ad_and_exact_hessian() {
    let catalog: Value =
        serde_json::from_str(include_str!("../../../docs/examples/catalog.json")).unwrap();
    let entry = catalog["examples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["runtime"]["case_id"] == "constraint-point-on-curve")
        .unwrap();
    for name in [
        "unclamped-end",
        "nonuniform-repeated-knot",
        "active-span-64-controls",
    ] {
        let input = &entry["runtime"]["presets"][name];
        let output: Value = serde_json::from_str(
            &rcmg_showcase::run_example("constraint-point-on-curve", &input.to_string()).unwrap(),
        )
        .unwrap();
        let result = &output["summary"];
        assert_eq!(result["converged"], true, "{name}: {result}");
        assert!(result["normalized_residual"].as_f64().unwrap() < 1.0e-4);
        // 冻结曲线和目标点；唯一可优化值是原参数实体，而非在前端替换一个点。
        for fixed in [0, 2] {
            assert_eq!(
                result["before_parameters"][fixed],
                result["after_parameters"][fixed]
            );
        }
        assert_ne!(
            result["before_parameters"][1],
            result["after_parameters"][1]
        );
        let range = if name == "unclamped-end" {
            [1.0, 4.0]
        } else {
            [0.0, 1.0]
        };
        let expected = range[0] + (range[1] - range[0]) * input["fraction"].as_f64().unwrap();
        assert!((result["after_parameters"][1][0].as_f64().unwrap() - expected).abs() < 2.0e-4);
        let mut ad = 0;
        for d in result["jacobian_diagnostics"].as_array().unwrap() {
            assert_eq!(d["source"], "SparseAutomaticDifferentiation");
            assert_eq!(d["finite_difference_evaluations"], 0);
            ad += d["automatic_evaluations"].as_u64().unwrap();
        }
        assert!(ad > 0, "{name}: no actual AD");
        let mut exact = 0;
        for d in result["hessian_diagnostics"].as_array().unwrap() {
            assert_eq!(d["finite_difference_evaluations"], 0);
            exact += d["exact_evaluations"].as_u64().unwrap();
        }
        assert!(exact > 0, "{name}: no actual exact Hessian");
        let probe = |frame: usize| {
            output["frames"][frame]["scene"]["labels"]
                .as_array()
                .unwrap()
                .iter()
                .find(|label| label["text"].as_str().unwrap().starts_with("q("))
                .unwrap()["point"]
                .clone()
        };
        assert_ne!(
            probe(0),
            probe(1),
            "{name}: parameter movement must be visible"
        );
    }
}

#[test]
fn all_representations_remain_callable_without_duplicate_preset_buttons() {
    for shape in [
        "line",
        "circle",
        "arc",
        "parabola",
        "hyperbola",
        "rational",
        "ellipse",
        "elliptic-arc",
        "bezier",
        "bspline",
        "bspline-open",
        "bspline-repeated",
        "bspline-large",
    ] {
        for mode in ["point", "parameter"] {
            let input = json!({"scale":1,"perturbation":0.15,"angle":0.8,"iterations":200,
                "method":"newton","curve":shape,"fraction":0.4,"solve_for":mode});
            let output: Value = serde_json::from_str(
                &rcmg_showcase::run_example("constraint-point-on-curve", &input.to_string())
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(
                output["summary"]["converged"], true,
                "{shape}/{mode}: {}",
                output["summary"]
            );
            assert!(output["summary"]["normalized_residual"].as_f64().unwrap() < 1.0e-4);
        }
    }
}
