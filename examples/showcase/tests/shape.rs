//! 独立解析值检验三种显式方向或权重驱动，长度 m，角度 rad。
use serde_json::{Value, json};
fn solve(id: &str, mut input: Value) -> Value {
    input["iterations"] = json!(200);
    let out: Value =
        serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap()).unwrap();
    let s = &out["summary"];
    assert_eq!(s["converged"], true, "{s}");
    assert_eq!(s["parameter_dof"]["remaining"], 0, "{s}");
    s.clone()
}
fn close(x: &Value, target: f64) {
    assert!(
        (x.as_f64().unwrap() - target).abs() < 0.0001,
        "{x} vs {target}"
    );
}
#[test]
fn recover_rational_and_spline_weights() {
    for spline in [true, false] {
        for h in [0.25, 0.62, 1., 1.38, 1.6] {
            let s = solve(
                "constraint-curve-weight",
                json!({"spline":spline,"rise_m":h}),
            );
            // t=1/2 处基函数为 1/4、1/2、1/4，中间控制点高 2 m。
            let w = h / (2. - h);
            close(&s["solved_weight"], w);
            close(&s["after_parameters"][1][0], w);
        }
    }
}
#[test]
fn directed_normals_and_bezier_tangents() {
    for t in [-1.45_f64, -0.61, 0., 0.43, 1.45] {
        let s = solve("constraint-normal-axis", json!({"tilt_rad":t}));
        let n = &s["unit_normal"];
        close(&n["x"], 0.);
        close(&n["y"], -t.sin());
        close(&n["z"], t.cos());
    }
    for t in [0.25_f64, 0.94, 1.35] {
        let s = solve("constraint-curve-direction", json!({"angle_rad":t}));
        let d = &s["start_derivative_m"];
        close(&d["x"], 2. * t.cos());
        close(&d["y"], 2. * t.sin());
        close(&d["z"], 0.);
    }
}
