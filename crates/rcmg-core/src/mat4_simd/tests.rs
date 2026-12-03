use super::*;
use crate::XYZW;
use core::ops::Mul;

#[test]
fn test_identity() {
    let m = Mat4Simd::identity();
    let mat4 = m.to_mat4();
    assert_eq!(mat4, Mat4::IDENTITY);
}

#[test]
fn test_mul() {
    let m1 = Mat4::from_cols(
        XYZW::new(1.0, 2.0, 3.0, 4.0),
        XYZW::new(5.0, 6.0, 7.0, 8.0),
        XYZW::new(9.0, 10.0, 11.0, 12.0),
        XYZW::new(13.0, 14.0, 15.0, 16.0),
    );
    let m2 = Mat4::from_cols(
        XYZW::new(2.0, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 2.0, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 2.0, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 2.0),
    );

    let s1 = Mat4Simd::from_mat4(m1);
    let s2 = Mat4Simd::from_mat4(m2);
    let result_simd = s1.mul(s2).to_mat4();
    let result_std = m1 * m2;

    // 手动比较每个元素
    assert!((result_simd.x_axis.x - result_std.x_axis.x).abs() < 1e-6);
    assert!((result_simd.x_axis.y - result_std.x_axis.y).abs() < 1e-6);
    assert!((result_simd.y_axis.x - result_std.y_axis.x).abs() < 1e-6);
    assert!((result_simd.y_axis.y - result_std.y_axis.y).abs() < 1e-6);
}

#[test]
fn test_transpose() {
    let m = Mat4::from_cols(
        XYZW::new(1.0, 2.0, 3.0, 4.0),
        XYZW::new(5.0, 6.0, 7.0, 8.0),
        XYZW::new(9.0, 10.0, 11.0, 12.0),
        XYZW::new(13.0, 14.0, 15.0, 16.0),
    );

    let s = Mat4Simd::from_mat4(m);
    let result_simd = s.transpose().to_mat4();
    let result_std = m.transpose();

    // 手动比较每个元素
    for i in 0..4 {
        for j in 0..4 {
            let simd_val = match i {
                0 => match j {
                    0 => result_simd.x_axis.x,
                    1 => result_simd.x_axis.y,
                    2 => result_simd.x_axis.z,
                    _ => result_simd.x_axis.w,
                },
                1 => match j {
                    0 => result_simd.y_axis.x,
                    1 => result_simd.y_axis.y,
                    2 => result_simd.y_axis.z,
                    _ => result_simd.y_axis.w,
                },
                2 => match j {
                    0 => result_simd.z_axis.x,
                    1 => result_simd.z_axis.y,
                    2 => result_simd.z_axis.z,
                    _ => result_simd.z_axis.w,
                },
                _ => match j {
                    0 => result_simd.w_axis.x,
                    1 => result_simd.w_axis.y,
                    2 => result_simd.w_axis.z,
                    _ => result_simd.w_axis.w,
                },
            };
            let std_val = match i {
                0 => match j {
                    0 => result_std.x_axis.x,
                    1 => result_std.x_axis.y,
                    2 => result_std.x_axis.z,
                    _ => result_std.x_axis.w,
                },
                1 => match j {
                    0 => result_std.y_axis.x,
                    1 => result_std.y_axis.y,
                    2 => result_std.y_axis.z,
                    _ => result_std.y_axis.w,
                },
                2 => match j {
                    0 => result_std.z_axis.x,
                    1 => result_std.z_axis.y,
                    2 => result_std.z_axis.z,
                    _ => result_std.z_axis.w,
                },
                _ => match j {
                    0 => result_std.w_axis.x,
                    1 => result_std.w_axis.y,
                    2 => result_std.w_axis.z,
                    _ => result_std.w_axis.w,
                },
            };
            assert!(
                (simd_val - std_val).abs() < 1e-6,
                "Mismatch at ({}, {}): {} vs {}",
                i,
                j,
                simd_val,
                std_val
            );
        }
    }
}

#[test]
fn test_determinant_identity() {
    let m = Mat4Simd::identity();
    assert!((m.determinant() - 1.0).abs() < 1e-6);
}

#[test]
fn test_determinant_diagonal() {
    let mat4 = Mat4::from_cols(
        XYZW::new(2.0, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 3.0, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 4.0, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 5.0),
    );
    let simd = Mat4Simd::from_mat4(mat4);
    assert!((simd.determinant() - 2.0 * 3.0 * 4.0 * 5.0).abs() < 1e-6);
}

#[test]
fn test_determinant_vs_mat4() {
    let mat4 = Mat4::from_cols(
        XYZW::new(1.0, 2.0, 3.0, 4.0),
        XYZW::new(5.0, 6.0, 7.0, 8.0),
        XYZW::new(9.0, 10.0, 11.0, 12.0),
        XYZW::new(13.0, 14.0, 15.0, 16.0),
    );
    let simd = Mat4Simd::from_mat4(mat4);
    assert!((simd.determinant() - mat4.determinant()).abs() < 1e-6);
}

#[test]
fn test_inverse_identity() {
    let m = Mat4Simd::identity();
    let inv = m.inverse();
    let result = inv.to_mat4();
    assert!((result.x_axis.x - 1.0).abs() < 1e-6);
    assert!((result.y_axis.y - 1.0).abs() < 1e-6);
    assert!((result.z_axis.z - 1.0).abs() < 1e-6);
    assert!((result.w_axis.w - 1.0).abs() < 1e-6);
}

#[test]
fn test_inverse_diagonal() {
    let mat4 = Mat4::from_cols(
        XYZW::new(2.0, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 3.0, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 4.0, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 5.0),
    );
    let simd = Mat4Simd::from_mat4(mat4);
    let inv = simd.inverse();
    let result = inv.to_mat4();
    assert!((result.x_axis.x - 0.5).abs() < 1e-6);
    assert!((result.y_axis.y - 1.0 / 3.0).abs() < 1e-6);
    assert!((result.z_axis.z - 0.25).abs() < 1e-6);
    assert!((result.w_axis.w - 0.2).abs() < 1e-6);
}

#[test]
fn test_inverse_multiply() {
    let mat4 = Mat4::from_cols(
        XYZW::new(1.0, 0.0, 0.0, 0.0),
        XYZW::new(2.0, 1.0, 0.0, 0.0),
        XYZW::new(0.0, 3.0, 1.0, 0.0),
        XYZW::new(0.0, 0.0, 4.0, 1.0),
    );
    let simd = Mat4Simd::from_mat4(mat4);
    let inv = simd.inverse();
    let identity = simd * inv;
    let result = identity.to_mat4();
    assert!((result.x_axis.x - 1.0).abs() < 1e-5);
    assert!((result.y_axis.y - 1.0).abs() < 1e-5);
    assert!((result.z_axis.z - 1.0).abs() < 1e-5);
    assert!((result.w_axis.w - 1.0).abs() < 1e-5);
}

#[test]
fn test_inverse_vs_mat4() {
    let mat4 = Mat4::from_cols(
        XYZW::new(1.0, 0.0, 0.0, 0.0),
        XYZW::new(2.0, 1.0, 0.0, 0.0),
        XYZW::new(0.0, 3.0, 1.0, 0.0),
        XYZW::new(0.0, 0.0, 4.0, 1.0),
    );
    let simd = Mat4Simd::from_mat4(mat4);
    let inv_simd = simd.inverse().to_mat4();
    let inv_std = mat4.inverse();
    assert!((inv_simd.x_axis.x - inv_std.x_axis.x).abs() < 1e-6);
    assert!((inv_simd.y_axis.y - inv_std.y_axis.y).abs() < 1e-6);
    assert!((inv_simd.z_axis.z - inv_std.z_axis.z).abs() < 1e-6);
    assert!((inv_simd.w_axis.w - inv_std.w_axis.w).abs() < 1e-6);
}
