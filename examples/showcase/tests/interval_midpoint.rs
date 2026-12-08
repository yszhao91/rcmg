//! JSON→规范Interval64→原始回执不能把最小正数窄化为零。
use rcmg_showcase::run_example;
use serde_json::Value;

#[test]
fn subnormal_point_survives_the_actual_consumer_boundary() {
    let output: Value = serde_json::from_str(
        &run_example("interval-midpoint", r#"{"bounds":[5e-324,5e-324]}"#).unwrap(),
    )
    .unwrap();
    assert_eq!(
        output["summary"]["midpoint"].as_f64(),
        Some(f64::from_bits(1))
    );
    assert_eq!(output["summary"]["midpoint_bits_hex"], "0000000000000001");
    assert_eq!(output["summary"]["inside"], true);
}

#[test]
fn reversed_or_wrong_length_bounds_are_explicit_errors() {
    for input in [
        r#"{"bounds":[2,1]}"#,
        r#"{"bounds":[1]}"#,
        r#"{"bounds":[1,2,3]}"#,
    ] {
        assert!(run_example("interval-midpoint", input).is_err());
    }
}
