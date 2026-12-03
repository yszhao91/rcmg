use super::*;

#[test]
fn test_catmull_rom() {
    let p0 = Vec3::new(0.0, 0.0, 0.0);
    let p1 = Vec3::new(1.0, 1.0, 0.0);
    let p2 = Vec3::new(2.0, 0.0, 0.0);
    let p3 = Vec3::new(3.0, 1.0, 0.0);

    let result = catmull_rom(p0, p1, p2, p3, 0.5);
    assert!(result.x > 1.0 && result.x < 2.0);
}

#[test]
fn test_bezier_cubic() {
    let p0 = Vec3::ZERO;
    let p1 = Vec3::new(1.0, 2.0, 0.0);
    let p2 = Vec3::new(2.0, 2.0, 0.0);
    let p3 = Vec3::new(3.0, 0.0, 0.0);

    let result = bezier_cubic(p0, p1, p2, p3, 0.0);
    assert_eq!(result, p0);

    let result = bezier_cubic(p0, p1, p2, p3, 1.0);
    assert!((result - p3).length() < 1e-5);
}

#[test]
fn test_smooth_damp() {
    let mut velocity = 0.0;
    let result = smooth_damp(0.0, 10.0, &mut velocity, 0.3, None, 0.016);
    assert!(result > 0.0 && result < 10.0);
    assert!(velocity > 0.0);
}

#[test]
fn test_smooth_damp_vec3() {
    let mut velocity = Vec3::ZERO;
    let result = smooth_damp_vec3(
        Vec3::ZERO,
        Vec3::new(10.0, 10.0, 10.0),
        &mut velocity,
        0.3,
        None,
        0.016,
    );
    assert!(result.x > 0.0 && result.x < 10.0);
}

#[test]
fn test_easing_functions() {
    use easing::*;

    assert!((expo_in(0.0) - 0.0).abs() < 1e-5);
    assert!((expo_out(1.0) - 1.0).abs() < 1e-5);
    assert!(elastic_in(0.5) < 0.0); // 弹性会超出范围
    assert!(bounce_out(0.5) > 0.0);
}
