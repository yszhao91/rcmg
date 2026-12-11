use super::support::*;
#[test]
fn fk_has_known_straight_and_rotated_positions() {
    let r = run(
        "robot-forward",
        json!({"angles":[0,0,0],"lengths":[1,1,0.5]}),
    );
    close(&r["summary"]["end_effector"][0], 2.5, 1e-8);
    let r = run(
        "robot-forward",
        json!({"angles":[std::f64::consts::FRAC_PI_2,0,0],"lengths":[1,1,0.5]}),
    );
    close(&r["summary"]["end_effector"][1], 2.5, 1e-6);
}
#[test]
fn gravity_zero_and_small_step_limit() {
    let r = run(
        "gravity-integration",
        json!({"steps":100,"dt":0.01,"gravity":0,"damping":0}),
    );
    close(&r["summary"]["position"][1], 10., 1e-6);
    let r = run(
        "gravity-integration",
        json!({"steps":100,"dt":0.01,"gravity":9.81,"damping":0}),
    );
    close(&r["summary"]["position"][1], 5.095, 0.1);
}
#[test]
fn pid_controls_original_body() {
    let r = run("pid-control", json!({"target":3,"kp":4,"kd":3.5}));
    close(&r["summary"]["error"], 0., 0.2);
}
#[test]
fn extrusion_volume_and_bim_quantities() {
    let r = run("cad-extrusion", json!({"width":2,"height":1,"distance":3}));
    assert!((volume(&r) - 6.).abs() < 1e-5);
    let r = run(
        "bim-quantities",
        json!({"length":4,"height":3,"thickness":0.2}),
    );
    close(&r["summary"]["volume_m3"], 2.4, 1e-10);
    close(&r["summary"]["area_m2"], 26.8, 1e-10);
}
#[test]
fn procedural_samples_and_paths_change_from_inputs() {
    let input = json!({"seed":42,"frequency":3,"size":8});
    assert_eq!(run("noise-field", input.clone()), run("noise-field", input));
    assert_eq!(
        run("graph-path", json!({"bridge_cost":0.5}))["summary"]["path"],
        json!([0, 1, 3, 4])
    );
    assert_eq!(
        run("graph-path", json!({"bridge_cost":4}))["summary"]["path"],
        json!([0, 2, 3, 4])
    );
}
#[test]
fn invalid_inputs_are_not_successful_outputs() {
    // 原奇数分区输入保留：对比请求逐规则回执，Simpson失败不能伪造为成功值。
    let integration = run("integration", json!({"a":0,"b":1,"intervals":3}));
    assert_eq!(integration["summary"]["status"], "contains_rejections");
    let rules = integration["summary"]["rules"].as_array().unwrap();
    assert_eq!(rules[1]["method"], "simpson");
    assert_eq!(rules[1]["status"], "rejected");
    assert_eq!(rules[1]["error_reason"], "InvalidInput");
    assert_eq!(rules[1]["value"], Value::Null);
    assert_eq!(rules[1]["evaluations"], 0);
    assert_eq!(rules[0]["status"], "evaluated");
    assert_eq!(rules[2]["status"], "evaluated");
    for (id, input) in [
        ("loop-subdivision", json!({"iterations":20})),
        ("cad-extrusion", json!({"width":2,"height":1,"distance":0})),
        ("normal-distribution", json!({"mean":0,"sigma":0})),
        ("unknown", json!({})),
    ] {
        assert!(rcmg_showcase::run_example(id, &input.to_string()).is_err());
    }
    assert!(rcmg_showcase::run_example("linear-solve", &" ".repeat(65537)).is_err());
}
