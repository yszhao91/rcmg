use super::isolate_roots;

#[test]
fn near_zero_crossing_sample_and_bracket_produce_one_root() {
    let roots = isolate_roots(
        &[0.0, 0.49, 0.5, 0.51, 1.0],
        |parameter| parameter - 0.5001,
        1.0e-3,
        1.0e-6,
        80,
    )
    .expect("线性变号函数必须可隔离");

    assert_eq!(roots.len(), 1);
    assert!((roots[0] - 0.5001).abs() <= 1.0e-3);
}

#[test]
fn near_zero_endpoint_and_adjacent_bracket_produce_one_root() {
    let roots = isolate_roots(
        &[0.0, 0.01, 1.0],
        |parameter| parameter - 0.0001,
        1.0e-3,
        1.0e-6,
        80,
    )
    .expect("端点附近的线性变号函数必须可隔离");

    assert_eq!(roots.len(), 1);
    assert!((roots[0] - 0.0001).abs() <= 1.0e-3);
}
