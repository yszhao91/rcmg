//! 独立检查接头几何、方向和有限弧的显示范围。
use serde_json::{Value, json};

fn run(id: &str, v: &Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &v.to_string()).unwrap()).unwrap()
}

#[test]
fn finite_joins_have_contact_and_directed_tangents() {
    for curve in ["arc-line", "arc-arc"] {
        for alignment in ["same", "opposite"] {
            for scale in [0.25, 1., 4.] {
                let input = json!({"scale":scale,"perturbation":0.15,"angle":0.8,"iterations":200,
                    "method":"auto","alignment":alignment,"curve":curve});
                let output = run("constraint-curve-tangent", &input);
                let summary = &output["summary"];
                assert_eq!(summary["converged"], true, "{input}: {summary}");
                let p: Vec<Vec<f64>> =
                    serde_json::from_value(summary["after_parameters"].clone()).unwrap();
                let b = &p[1];
                let sign = if alignment == "same" { 1. } else { -1. };
                let contact = if curve == "arc-line" {
                    &b[0..3]
                } else {
                    &b[3..6]
                };
                for i in 0..3 {
                    assert!((contact[i] - p[0][6 + i]).abs() < 1e-4, "{input}: {p:?}");
                }
                // 首弧终点切向为 +X，第二段必须同向或反向。弧的切向由带符号半径旋转得到。
                let (tx, ty) = if curve == "arc-line" {
                    (b[3] - b[0], b[4] - b[1])
                } else {
                    let r = (b[3] - b[0]).hypot(b[4] - b[1]);
                    assert!((r - (b[6] - b[0]).hypot(b[7] - b[1])).abs() < 1e-4);
                    (sign * (b[1] - b[4]), sign * (b[3] - b[0]))
                };
                assert!(
                    tx * sign > 0. && ty.abs() / tx.hypot(ty) < 1e-4,
                    "{input}: {p:?}"
                );
            }
        }
    }
}

#[test]
fn radius_binding_does_not_draw_a_full_support_circle() {
    for id in [
        "constraint-arc-length-points",
        "constraint-arc-sweep-angle-points",
    ] {
        let mut input =
            json!({"scale":1,"perturbation":0.15,"angle":0.8,"iterations":200,"branch":"minor"});
        let out = run(id, &input);
        let lines = out["scene"]["lines"].as_array().unwrap();
        let paths: Vec<_> = lines
            .iter()
            .filter_map(|l| l["points"].as_array())
            .filter(|p| p.len() > 3)
            .collect();
        assert_eq!(paths.len(), 1);
        assert!(paths[0].iter().all(|p| p[0].as_f64().unwrap() > 0.6));
        input["branch"] = json!("reflex");
        assert!(rcmg_showcase::run_example(id, &input.to_string()).is_err());
    }
}

#[test]
fn sagitta_recovers_radius_projection_and_midpoint_on_both_branches() {
    for chord in [0.6, 1.6, 2.0] {
        for rise in [0.25, 0.5 * chord, 1.5] {
            for (bulge, sign) in [("up", 1.), ("down", -1.)] {
                let input = json!({"chord_m":chord,"sagitta_m":rise,"bulge":bulge,
                    "probe_x_m":0.,"probe_y_m":1.5*sign,"iterations":200,"method":"auto"});
                let out = run("constraint-system-chord-sagitta", &input);
                let summary = &out["summary"];
                assert_eq!(summary["converged"], true, "{input}: {summary}");
                assert_eq!(summary["parameter_dof"]["remaining"], 0);
                let a = &summary["arc"];
                let radius = chord * chord / (8. * rise) + rise / 2.;
                assert!(
                    (a["radius_m"].as_f64().unwrap() - radius).abs() < 1e-4,
                    "{input}: {a}"
                );
                assert!((a["midpoint_m"][1].as_f64().unwrap() - sign * rise).abs() < 1e-4);
                assert!((a["distance_m"].as_f64().unwrap() - (1.5 - rise)).abs() < 1e-4);
                assert!((a["parameter"].as_f64().unwrap() - 0.5).abs() < 1e-4);
            }
        }
    }
}
