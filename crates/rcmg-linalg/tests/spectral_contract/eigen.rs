use super::support::*;
use rcmg_linalg::{Eigen3, SpectralError, eigen::Eigen4};

#[test]
fn indefinite_equal_modulus_eigenvalues_keep_their_signs() {
    let a = vec![0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 2.0];
    let (e, report) = Eigen3::try_new_symmetric(mat3(&a), 64, 1e-12).unwrap();
    let e = e.sort_descending();
    assert!(report.converged);
    let values = [e.eigenvalues.x, e.eigenvalues.y, e.eigenvalues.z];
    for (actual, expected) in values.into_iter().zip([2.0, 1.0, -1.0]) {
        close(actual, expected, 2e-10);
    }
    eigen_residual(&a, &rows3(e.eigenvectors), &values, 3, 1.0);
}

#[test]
fn signed_rotated_repeated_and_scaled_spectrum_is_verified_by_residual() {
    let q = rotation(4, 0.37);
    let spectrum = [3.0, 2.0, 2.0, -1.0];
    for scale in [1e-200, 1.0, 1e200] {
        let a: Vec<_> = (0..16)
            .map(|i| {
                (0..4)
                    .map(|k| q[i / 4 * 4 + k] * spectrum[k] * q[i % 4 * 4 + k])
                    .sum::<f64>()
                    * scale
            })
            .collect();
        let (e, report) = Eigen4::try_new_symmetric(mat4(&a), 64, 1e-12).unwrap();
        let e = e.sort_descending();
        assert!(report.converged);
        let values = [
            e.eigenvalues.x,
            e.eigenvalues.y,
            e.eigenvalues.z,
            e.eigenvalues.w,
        ];
        for (actual, expected) in values.into_iter().zip(spectrum) {
            close(actual / scale, expected, 2e-10);
        }
        eigen_residual(&a, &rows4(e.eigenvectors), &values, 4, scale);
    }
}

#[test]
fn symmetric_checked_entry_rejects_asymmetry_nan_and_unconverged_budget() {
    assert!(matches!(
        Eigen3::try_new_symmetric(
            mat3(&[1.0, 1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0]),
            64,
            1e-12
        ),
        Err(SpectralError::NotSymmetric)
    ));
    assert!(matches!(
        Eigen3::try_new_symmetric(mat3(&[f64::NAN; 9]), 64, 1e-12),
        Err(SpectralError::NonFiniteInput)
    ));
    let a = mat3(&[4.0, 0.5, 0.2, 0.5, 2.0, 0.3, 0.2, 0.3, 1.0]);
    assert!(matches!(
        Eigen3::try_new_symmetric(a, 1, 1e-12),
        Err(SpectralError::NoConvergence)
    ));
}
