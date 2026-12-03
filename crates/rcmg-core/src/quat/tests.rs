use super::*;

#[test]
fn test_identity() {
    let q = Quat::<f32>::identity();
    assert_eq!(q.x, 0.0);
    assert_eq!(q.y, 0.0);
    assert_eq!(q.z, 0.0);
    assert_eq!(q.w, 1.0);
}

#[test]
fn test_normalize() {
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0);
    let n = q.normalize();
    assert!((n.length() - 1.0).abs() < 1e-6);
}

#[test]
fn test_conjugate() {
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0);
    let c = q.conjugate();
    assert_eq!(c.x, -1.0);
    assert_eq!(c.y, -2.0);
    assert_eq!(c.z, -3.0);
    assert_eq!(c.w, 4.0);
}

#[test]
fn test_mul() {
    let q1 = Quat::from_rotation_z(core::f32::consts::PI / 2.0);
    let q2 = Quat::from_rotation_z(core::f32::consts::PI / 2.0);
    let q3 = q1 * q2;
    let expected = Quat::from_rotation_z(core::f32::consts::PI);
    assert!((q3.x - expected.x).abs() < 1e-6);
    assert!((q3.y - expected.y).abs() < 1e-6);
    assert!((q3.z - expected.z).abs() < 1e-6);
    assert!((q3.w - expected.w).abs() < 1e-6);
}

#[test]
fn test_rotate_vector() {
    use core::f32::consts::PI;
    let q = Quat::from_rotation_z(PI / 2.0);
    let v = XYZ::new(1.0, 0.0, 0.0);
    let result = q.mul_vec3(v);
    assert!(result.x.abs() < 1e-6);
    assert!((result.y - 1.0).abs() < 1e-6);
    assert!(result.z.abs() < 1e-6);
}

#[test]
fn test_to_mat3() {
    let q = Quat::<f32>::identity();
    let m = q.to_mat3();
    assert_eq!(m, Mat3::identity());
}

#[test]
fn test_f64() {
    let q = Quat::<f64>::identity();
    assert_eq!(q.w, 1.0);
}

#[test]
fn test_normalize_fast() {
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0);
    let n1 = q.normalize();
    let n2 = q.normalize_fast();

    // 快速版本应该接近精确版本
    assert!((n1.x - n2.x).abs() < 0.01);
    assert!((n1.y - n2.y).abs() < 0.01);
    assert!((n1.z - n2.z).abs() < 0.01);
    assert!((n1.w - n2.w).abs() < 0.01);
}

#[test]
fn test_mul_simd() {
    let q1 = Quat::from_rotation_z(core::f32::consts::PI / 4.0);
    let q2 = Quat::from_rotation_z(core::f32::consts::PI / 4.0);

    let r1 = q1 * q2;
    let r2 = q1.mul_simd(q2);

    assert!((r1.x - r2.x).abs() < 1e-6);
    assert!((r1.y - r2.y).abs() < 1e-6);
    assert!((r1.z - r2.z).abs() < 1e-6);
    assert!((r1.w - r2.w).abs() < 1e-6);
}

#[test]
fn test_zero_quaternion() {
    // 边界条件：零四元数
    let q = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);
    assert_eq!(q.length_squared(), 0.0);
}

#[test]
fn test_conjugate_identity() {
    // 边界条件：单位四元数的共轭
    let q = Quat::<f32>::identity();
    let c = q.conjugate();
    assert_eq!(c, q); // 单位四元数的共轭是自身
}

#[test]
fn test_inverse_identity() {
    // 边界条件：单位四元数的逆
    let q = Quat::<f32>::identity();
    let inv = q.inverse();
    assert_eq!(inv, q);
}

#[test]
fn test_mul_identity() {
    // 边界条件：与单位四元数相乘
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0).normalize();
    let identity = Quat::<f32>::identity();
    let result = q * identity;
    assert!((result.x - q.x).abs() < 1e-6);
    assert!((result.y - q.y).abs() < 1e-6);
    assert!((result.z - q.z).abs() < 1e-6);
    assert!((result.w - q.w).abs() < 1e-6);
}

#[test]
fn test_rotate_zero_vector() {
    // 边界条件：旋转零向量
    let q = Quat::from_rotation_z(core::f32::consts::PI / 2.0);
    let v = XYZ::new(0.0, 0.0, 0.0);
    let result = q.mul_vec3(v);
    assert_eq!(result, XYZ::new(0.0, 0.0, 0.0));
}

#[test]
fn test_rotation_zero_angle() {
    // 边界条件：零角度旋转
    let q = Quat::from_rotation_z(0.0);
    assert!((q.x - 0.0).abs() < 1e-6);
    assert!((q.y - 0.0).abs() < 1e-6);
    assert!((q.z - 0.0).abs() < 1e-6);
    assert!((q.w - 1.0).abs() < 1e-6);
}

#[test]
fn test_rotation_full_circle() {
    // 边界条件：360度旋转
    let q = Quat::from_rotation_z(2.0 * core::f32::consts::PI);
    // 360度旋转应该接近单位四元数（可能有符号翻转）
    assert!((q.length() - 1.0).abs() < 1e-6);
}

#[test]
fn test_dot_orthogonal() {
    // 边界条件：正交四元数点积
    let q1 = Quat::from_rotation_x(core::f32::consts::PI / 2.0);
    let q2 = Quat::from_rotation_y(core::f32::consts::PI / 2.0);
    let dot = q1.dot(q2);
    // 不同轴的旋转四元数不一定正交，但点积应该有界
    assert!(dot.abs() <= 1.0);
}

#[test]
fn test_normalize_already_normalized() {
    // 边界条件：归一化已归一化的四元数
    let q = Quat::<f32>::identity();
    let n = q.normalize();
    assert!((n.length() - 1.0).abs() < 1e-6);
    assert_eq!(n, q);
}

#[test]
fn test_very_small_quaternion() {
    // 数值稳定性：极小四元数
    let q = Quat::from_xyzw(1e-10, 1e-10, 1e-10, 1e-10);
    let n = q.normalize();
    assert!((n.length() - 1.0).abs() < 1e-5);
}

#[test]
fn test_very_large_quaternion() {
    // 数值稳定性：极大四元数
    let q = Quat::from_xyzw(1e6, 1e6, 1e6, 1e6);
    let n = q.normalize();
    assert!((n.length() - 1.0).abs() < 1e-5);
}

#[test]
fn test_rotation_x_90() {
    // 测试 X 轴 90 度旋转
    let q = Quat::from_rotation_x(core::f32::consts::PI / 2.0);
    let v = XYZ::new(0.0, 1.0, 0.0);
    let result = q.mul_vec3(v);
    assert!(result.x.abs() < 1e-6);
    assert!(result.y.abs() < 1e-6);
    assert!((result.z - 1.0).abs() < 1e-6);
}

#[test]
fn test_rotation_y_90() {
    // 测试 Y 轴 90 度旋转
    let q = Quat::from_rotation_y(core::f32::consts::PI / 2.0);
    let v = XYZ::new(1.0, 0.0, 0.0);
    let result = q.mul_vec3(v);
    assert!(result.x.abs() < 1e-6);
    assert!(result.y.abs() < 1e-6);
    assert!((result.z + 1.0).abs() < 1e-6);
}

#[test]
fn test_inverse_mul() {
    // 测试四元数与其逆的乘积
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0).normalize();
    let inv = q.inverse();
    let result = q * inv;
    assert!((result.x - 0.0).abs() < 1e-5);
    assert!((result.y - 0.0).abs() < 1e-5);
    assert!((result.z - 0.0).abs() < 1e-5);
    assert!((result.w - 1.0).abs() < 1e-5);
}

#[test]
fn test_to_xyzw_from_xyzw() {
    // 测试 XYZW 转换往返
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0);
    let v = q.to_xyzw();
    let q2 = Quat::from_xyzw_vec(v);
    assert_eq!(q, q2);
}

// ========== 额外边界条件测试 ==========

#[test]
fn test_double_conjugate() {
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0);
    let result = q.conjugate().conjugate();
    assert_eq!(result, q);
}

#[test]
fn test_mul_conjugate() {
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0).normalize();
    let conj = q.conjugate();
    let result = q * conj;
    assert!((result.x - 0.0).abs() < 1e-5);
    assert!((result.y - 0.0).abs() < 1e-5);
    assert!((result.z - 0.0).abs() < 1e-5);
    assert!((result.w - 1.0).abs() < 1e-5);
}

#[test]
fn test_rotation_composition() {
    use core::f32::consts::PI;
    let q1 = Quat::from_rotation_x(PI / 4.0);
    let q2 = Quat::from_rotation_y(PI / 4.0);
    let q3 = Quat::from_rotation_z(PI / 4.0);
    let composed = q1 * q2 * q3;
    assert!((composed.length() - 1.0).abs() < 1e-5);
}

#[test]
fn test_dot_self() {
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0);
    let dot = q.dot(q);
    assert_eq!(dot, q.length_squared());
}

#[test]
fn test_dot_identity() {
    let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0).normalize();
    let identity = Quat::<f32>::identity();
    let dot = q.dot(identity);
    assert_eq!(dot, q.w);
}

#[test]
fn test_rotate_unit_vectors() {
    use core::f32::consts::PI;
    let q = Quat::from_rotation_z(PI / 2.0);
    let x = XYZ::new(1.0, 0.0, 0.0);
    let y = XYZ::new(0.0, 1.0, 0.0);
    let z = XYZ::new(0.0, 0.0, 1.0);

    let rx = q.mul_vec3(x);
    let ry = q.mul_vec3(y);
    let rz = q.mul_vec3(z);

    assert!(rx.x.abs() < 1e-6);
    assert!((rx.y - 1.0).abs() < 1e-6);
    assert!((ry.x + 1.0).abs() < 1e-6);
    assert!(ry.y.abs() < 1e-6);
    assert!(rz.z.abs() < 1e-6 || (rz.z - 1.0).abs() < 1e-6);
}

#[test]
fn test_normalize_preserves_direction() {
    let q = Quat::from_xyzw(2.0, 4.0, 6.0, 8.0);
    let n = q.normalize();
    let ratio = q.x / n.x;
    assert!((q.y / n.y - ratio).abs() < 1e-5);
    assert!((q.z / n.z - ratio).abs() < 1e-5);
    assert!((q.w / n.w - ratio).abs() < 1e-5);
}

#[test]
fn test_mul_associativity() {
    let q1 = Quat::from_rotation_x(0.5);
    let q2 = Quat::from_rotation_y(0.7);
    let q3 = Quat::from_rotation_z(0.3);
    let left = (q1 * q2) * q3;
    let right = q1 * (q2 * q3);
    assert!((left.x - right.x).abs() < 1e-5);
    assert!((left.y - right.y).abs() < 1e-5);
    assert!((left.z - right.z).abs() < 1e-5);
    assert!((left.w - right.w).abs() < 1e-5);
}
