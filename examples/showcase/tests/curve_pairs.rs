//! 用解析切点与已知曲率验证全部有序组合，不用求解残差自证。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
const FAMILIES: [&str; 10] = [
    "line",
    "arc",
    "circle",
    "ellipse",
    "elliptic-arc",
    "parabola",
    "hyperbola",
    "bezier",
    "rational",
    "bspline",
];

fn solve(a: &str, b: &str, order: &str, alignment: &str, s: f64) -> Value {
    let input = json!({"scale":s,"angle":0.8,"perturbation":0.15,"iterations":200,"method":"auto","curve_a":a,"curve_b":b,"alignment":alignment,"continuity":order});
    let out = run_example("constraint-curve-continuity", &input.to_string())
        .unwrap_or_else(|e| panic!("{input} {e:?}"));
    serde_json::from_str::<Value>(&out).unwrap()["summary"].take()
}

#[test]
fn ordered_joins_use_native_parameters_and_distinguish_incompatible_curvature() {
    let mut failures = vec![];
    for a in FAMILIES {
        for b in FAMILIES {
            for order in ["G0", "G1", "G2"] {
                for alignment in ["same", "opposite"] {
                    let out = solve(a, b, order, alignment, 1.);
                    let expected = order != "G2" || (a == "line") == (b == "line");
                    let join = &out["join"];
                    let sign = if alignment == "same" { 1. } else { -1. };
                    let ok = out["converged"] == expected
                        && out["before_join"]["gap_m"].as_f64().unwrap() > 0.01
                        && (!expected
                            || (join["gap_m"].as_f64().unwrap() < 2e-5
                                && (join["tangent_dot"].as_f64().unwrap() - sign).abs() < 2e-5
                                && [("curvature_a_per_m", a), ("curvature_b_per_m", b)]
                                    .into_iter()
                                    .all(|(k, name)| {
                                        let y = if name == "line" { 0. } else { 1. };
                                        (join[k][1].as_f64().unwrap() - y).abs() < 2e-5
                                            && join[k][0].as_f64().unwrap().abs() < 4e-5
                                    })));
                    if !ok {
                        failures.push(format!(
                            "{a} {b} {order} {alignment} {} {join}",
                            out["converged"]
                        ));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures, first {:?} ",
        failures.len(),
        failures.first()
    );
}

#[test]
fn curvature_respects_scale_and_reversal() {
    for scale in [0.25, 4.] {
        for b in FAMILIES.into_iter().skip(1) {
            let out = solve("arc", b, "G2", "opposite", scale);
            assert_eq!(out["converged"], true, "{scale} {b} {out}");
            assert!(
                (out["join"]["curvature_b_per_m"][1].as_f64().unwrap() - 1. / scale).abs() < 0.0001
            );
        }
    }
}
