//! 只检验私有严格准入；错误仍由原慢路按原顺序报告。
use super::*;

#[test]
fn exact_unit_linear_certificate_never_accepts_near_identity_or_invalid_input() {
    let mut matrix = Mat4::<f64>::IDENTITY;
    matrix.x_axis.y = -0.0;
    matrix.z_axis.w = -0.0;
    matrix.w_axis = XYZW::new(0.1234567, 17.31, -0.0, 1.0);
    assert!(exact_identity_linear_factors(&matrix, 0.0).is_some());
    assert!(exact_identity_linear_factors(&matrix, -0.0).is_some());
    for invalid in [-1.0, 1.0, f64::NAN, f64::INFINITY] {
        assert!(exact_identity_linear_factors(&matrix, invalid).is_none());
    }
    matrix.y_axis.x = f64::from_bits(1);
    assert!(exact_identity_linear_factors(&matrix, 1e-5).is_none());
    matrix.y_axis.x = 0.0;
    matrix.x_axis.x = f64::from_bits(1.0f64.to_bits() + 1);
    assert!(exact_identity_linear_factors(&matrix, 1e-5).is_none());
    matrix.x_axis.x = -1.0;
    assert!(exact_identity_linear_factors(&matrix, 1e-5).is_none());
    matrix.x_axis.x = 1.0;
    matrix.w_axis.x = f64::INFINITY;
    assert!(exact_identity_linear_factors(&matrix, 1e-5).is_none());
    matrix.w_axis.x = 0.0;
    matrix.w_axis.w = 0.0;
    assert!(exact_identity_linear_factors(&matrix, 1e-5).is_none());
}

#[test]
fn failed_certificate_keeps_original_tolerance_nonfinite_and_affine_priority() {
    use TrsDecompositionError as Error;
    let mut matrix = Mat4::<f32>::IDENTITY;
    matrix.w_axis.x = f32::INFINITY;
    matrix.x_axis.w = 1.0;
    assert_eq!(
        matrix.try_inverse_trs(f32::NAN),
        Err(Error::InvalidTolerance)
    );
    assert_eq!(matrix.try_inverse_trs(1e-5), Err(Error::NonFinite));
    matrix.w_axis.x = 0.0;
    assert_eq!(matrix.try_inverse_trs(1e-5), Err(Error::NonAffine));
    matrix.x_axis.w = 0.0;
    matrix.x_axis.x = 0.0;
    assert_eq!(matrix.try_inverse_trs(1e-5), Err(Error::Singular));
}
