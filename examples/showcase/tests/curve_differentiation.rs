//! 同源示例实际运行；核对可观察几何/原生域，不只比较两个程序一致。
use serde_json::{Value, json};

fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap()).unwrap()
}

#[test]
fn curve_ad_demo_exposes_nonunit_native_domain_and_real_derivatives() {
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
        let input = json!({"family":family,"origin_m":0.,"scale_m":2.,"fraction":0.37,"weight":2.,"segments":32,"arrow_scale":0.2});
        let out = run("curve-differentiation", &input);
        let s = &out["summary"];
        assert_eq!(s["source_unchanged"], true);
        assert!(
            s["max_derivative_difference"].as_f64().unwrap() < 1e-10,
            "{family}: {s}"
        );
        assert_eq!(out["scene"]["lines"].as_array().unwrap().len(), 3);
        assert_eq!(out["scene"]["labels"].as_array().unwrap().len(), 3);
        if family == "bspline" {
            assert_eq!(s["native_domain"], json!([2., 5.]));
        }
        if family == "parabola" {
            assert_eq!(s["first_m_per_parameter"][0], 2.);
            assert_eq!(s["second_m_per_parameter2"], json!([0., 4., 0.]));
        }
    }
}

#[test]
fn length_demo_checks_real_geometry_and_fixed_mismatch_separately() {
    for (initial, target, fixed, converged) in [
        (0.5, 1., false, true),
        (1., 1., true, true),
        (0.5, 1., true, false),
        (2., 0.5, false, true),
    ] {
        let input = json!({"scale":1.,"perturbation":0.1,"angle":0.8,"iterations":200,"method":"auto",
            "initial_length_m":initial,"target_length_m":target,"fixed_source":fixed});
        let out = run("constraint-curve-length", &input);
        let s = &out["summary"];
        assert_eq!(s["converged"], converged, "{s}");
        let actual = s["actual_endpoint_distance_m"].as_f64().unwrap();
        assert!(
            (actual - if fixed { initial } else { target }).abs() < 1e-5,
            "{s}"
        );
        let p = s["after_parameters"][0].as_array().unwrap();
        let distance = (0..3)
            .map(|i| (p[i + 3].as_f64().unwrap() - p[i].as_f64().unwrap()).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((actual - distance).abs() < 1e-14);
    }
}
