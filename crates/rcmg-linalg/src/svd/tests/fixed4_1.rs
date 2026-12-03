use crate::svd::SVD4;
use approx::assert_relative_eq;
use rcmg_core::{Mat4, XYZW};
#[test]
fn test_svd4_diagonal_matrix() {
    let matrix = Mat4::from_cols(
        XYZW::new(4.0, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 3.0, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 2.0, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 1.0),
    );

    let svd = SVD4::decompose(matrix, 100, 1e-10).unwrap();

    assert_relative_eq!(svd.singular_values.x, 4.0, epsilon = 1e-5);
    assert_relative_eq!(svd.singular_values.y, 3.0, epsilon = 1e-5);
    assert_relative_eq!(svd.singular_values.z, 2.0, epsilon = 1e-5);
    assert_relative_eq!(svd.singular_values.w, 1.0, epsilon = 1e-5);
}

#[test]
fn test_svd4_identity_matrix() {
    let matrix = Mat4::<f32>::identity();
    let svd = SVD4::decompose(matrix, 100, 1e-10).unwrap();

    assert_relative_eq!(svd.singular_values.x, 1.0, epsilon = 1e-5);
    assert_relative_eq!(svd.singular_values.y, 1.0, epsilon = 1e-5);
    assert_relative_eq!(svd.singular_values.z, 1.0, epsilon = 1e-5);
    assert_relative_eq!(svd.singular_values.w, 1.0, epsilon = 1e-5);

    assert_eq!(svd.rank(1e-6), 4);
}

#[test]
fn test_svd4_rank() {
    let matrix = Mat4::from_cols(
        XYZW::new(1.0, 2.0, 3.0, 4.0),
        XYZW::new(2.0, 4.0, 6.0, 8.0),
        XYZW::new(3.0, 6.0, 9.0, 12.0),
        XYZW::new(0.0, 0.0, 0.0, 1.0),
    );

    let svd = SVD4::decompose(matrix, 100, 1e-10).unwrap();
    let rank = svd.rank(1e-5);

    assert_eq!(rank, 2);
}

#[test]
fn test_svd4_u_orthogonality() {
    let matrix = Mat4::from_cols(
        XYZW::new(1.0_f32, 2.0, 3.0, 4.0),
        XYZW::new(5.0_f32, 6.0, 7.0, 8.0),
        XYZW::new(9.0_f32, 10.0, 11.0, 13.0),
        XYZW::new(13.0_f32, 14.0, 16.0, 17.0),
    );
    let svd = SVD4::decompose(matrix, 100, 1e-10_f32).unwrap();
    let u_t = svd.u.transpose();
    let product = svd.u * u_t;
    let identity = Mat4::identity();
    assert_relative_eq!(product.x_axis.x, identity.x_axis.x, epsilon = 1e-4);
    assert_relative_eq!(product.y_axis.y, identity.y_axis.y, epsilon = 1e-4);
    assert_relative_eq!(product.z_axis.z, identity.z_axis.z, epsilon = 1e-4);
    assert_relative_eq!(product.w_axis.w, identity.w_axis.w, epsilon = 1e-4);
}

#[test]
fn test_svd4_v_orthogonality() {
    let matrix = Mat4::from_cols(
        XYZW::new(1.0_f32, 2.0, 3.0, 4.0),
        XYZW::new(5.0_f32, 6.0, 7.0, 8.0),
        XYZW::new(9.0_f32, 10.0, 11.0, 13.0),
        XYZW::new(13.0_f32, 14.0, 16.0, 17.0),
    );
    let svd = SVD4::decompose(matrix, 100, 1e-10_f32).unwrap();
    let v_t = svd.v.transpose();
    let product = svd.v * v_t;
    let identity = Mat4::identity();
    assert_relative_eq!(product.x_axis.x, identity.x_axis.x, epsilon = 1e-4);
    assert_relative_eq!(product.y_axis.y, identity.y_axis.y, epsilon = 1e-4);
    assert_relative_eq!(product.z_axis.z, identity.z_axis.z, epsilon = 1e-4);
    assert_relative_eq!(product.w_axis.w, identity.w_axis.w, epsilon = 1e-4);
}

#[test]
fn test_svd4_condition_number() {
    let matrix = Mat4::from_cols(
        XYZW::new(1e6_f32, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 1.0_f32, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 1.0_f32, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 1e-6_f32),
    );
    let svd = SVD4::decompose(matrix, 100, 1e-10_f32).unwrap();
    let cond = svd.condition_number();
    assert!(cond > 1e10);
}

#[test]
fn test_svd4_pseudo_inverse() {
    let matrix = Mat4::from_cols(
        XYZW::new(1.0, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 2.0, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 3.0, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 4.0),
    );
    let svd = SVD4::decompose(matrix, 100, 1e-10).unwrap();
    let pinv = svd.pseudo_inverse(1e-10);
    let expected = Mat4::from_cols(
        XYZW::new(1.0, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 0.5, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 1.0 / 3.0, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 0.25),
    );
    let pinv_expected = pinv;
    assert_relative_eq!(pinv_expected.x_axis.x, expected.x_axis.x, epsilon = 1e-5);
    assert_relative_eq!(pinv_expected.y_axis.y, expected.y_axis.y, epsilon = 1e-5);
    assert_relative_eq!(pinv_expected.z_axis.z, expected.z_axis.z, epsilon = 1e-5);
    assert_relative_eq!(pinv_expected.w_axis.w, expected.w_axis.w, epsilon = 1e-5);
}
