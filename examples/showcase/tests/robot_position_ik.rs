//! 从真实示例入口核对位置误差与奇异停滞，不允许None分支伪装正常目标通过。
use serde_json::{Value, json};
fn run(x: f64, y: f64, seed: [f64; 3]) -> Value {
    let input = json!({"lengths_m":[1,1,0.5],"initial_angles_rad":seed,
 "target_x_m":x,"target_y_m":y,"max_iterations":200,"tolerance_m":1e-6,"initial_damping":0.01});
    serde_json::from_str(
        &rcmg_showcase::run_example("robot-position-ik", &input.to_string()).unwrap(),
    )
    .unwrap()
}
#[test]
fn normal_targets_have_real_verified_solutions() {
    for (x, y) in [(1.5, 1.5), (2., 0.), (0., 2.), (1., 1.)] {
        let r = run(x, y, [0.2, 0.4, -0.1]);
        let s = &r["summary"];
        assert_eq!(s["status"], "converged");
        assert!(s["position_residual_m"].as_f64().unwrap() < 1e-6);
    }
}
#[test]
fn stationary_initial_state_and_outer_reach_are_distinct() {
    let singular = run(2., 0., [0.; 3]);
    assert_eq!(singular["summary"]["status"], "unresolved");
    assert_eq!(singular["summary"]["outside_outer_reach"], false);
    let outside = run(3., 0., [0.2, 0.4, -0.1]);
    assert_eq!(outside["summary"]["status"], "unresolved");
    assert_eq!(outside["summary"]["outside_outer_reach"], true);
}
