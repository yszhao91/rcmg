//! 独立解析盒体/高度场预期值；不以Owner自身输出互相证明。
use serde_json::{Value, json};

fn run(v: Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example("physics-body-data", &v.to_string()).unwrap())
        .unwrap()
}

#[test]
fn signed_rectangular_heightfield_retains_axes_and_metre_scales() {
    let output = run(json!({"kind":"heightfield","samples_x":3,"samples_z":2,
        "heights":[-1,0,2,1,0,-2],"scale_m":[4,3,6],"position_m":[10,1,-2],"rotation_xyzw":[0,0,0,1]}));
    assert_eq!(
        output["summary"]["local_bounds_m"],
        json!({"min":[-2.,-6.,-3.],"max":[2.,6.,3.]})
    );
    assert_eq!(
        output["summary"]["world_bounds_m"],
        json!({"min":[8.,-5.,-5.],"max":[12.,7.,1.]})
    );
    assert_eq!(output["summary"]["id"], "18446744073709551615");
    assert_eq!(output["scene"]["lines"].as_array().unwrap().len(), 24);
}

#[test]
fn box_rotation_and_invalid_quaternion_are_checked_by_original_owner() {
    let half = core::f64::consts::FRAC_1_SQRT_2;
    let mut input = json!({"kind":"box","half_extents_m":[0.5,1,0.25],"position_m":[2,3,4],
        "rotation_xyzw":[0,0,half,half]});
    let output = run(input.clone());
    for (got, want) in output["summary"]["world_bounds_m"]["max"]
        .as_array()
        .unwrap()
        .iter()
        .zip([3., 3.5, 4.25])
    {
        assert!((got.as_f64().unwrap() - want).abs() < 1e-6);
    }
    input["rotation_xyzw"] = json!([0, 0, 0, 2]);
    assert!(rcmg_showcase::run_example("physics-body-data", &input.to_string()).is_err());
}
