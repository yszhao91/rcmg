use super::support::*;
use rcmg_core::{Mat3, XYZ};
use rcmg_linalg::{DenseMatrix, DenseSvd, DenseSvdOptions, SVD3, SpectralError, svd::SVD4};

#[test]
fn fixed_four_matches_known_rotated_spectrum_and_full_bases() {
    for spectrum in [[4.0, 3.0, 2.0, 1.0], [4.0, 2.0, 0.0, 0.0], [0.0; 4]] {
        let a = known_matrix(4, 4, &spectrum, 1.0);
        let (s, report) = SVD4::decompose_checked(mat4(&a), 64, 1e-12).unwrap();
        assert!(report.converged);
        let sigma = [
            s.singular_values.x,
            s.singular_values.y,
            s.singular_values.z,
            s.singular_values.w,
        ];
        for (actual, expected) in sigma.into_iter().zip(spectrum) {
            close(actual, expected, 2e-10);
        }
        orthogonal(&rows4(s.u), 4, 4, 2e-10);
        orthogonal(&rows4(s.v), 4, 4, 2e-10);
        reconstruction(&a, &rows4(s.u), &sigma, &rows4(s.v), (4, 4), 1.0);
    }
}

#[test]
fn fixed_and_dynamic_use_equivalent_spectra_with_checked_budget() {
    let a = known_matrix(3, 3, &[4.0, 2.0, 0.5], 1.0);
    let (s, report) = SVD3::decompose_checked(mat3(&a), 64, 1e-12).unwrap();
    let dynamic = DenseSvd::decompose(
        &DenseMatrix::new(3, 3, a.clone()).unwrap(),
        DenseSvdOptions::default(),
    )
    .unwrap();
    assert_eq!(report, dynamic.diagnostics());
    assert_eq!(
        [
            s.singular_values.x,
            s.singular_values.y,
            s.singular_values.z
        ],
        dynamic.singular_values()
    );
    assert!(matches!(
        SVD3::decompose_checked(mat3(&a), 1, 1e-12),
        Err(SpectralError::NoConvergence)
    ));
    assert!(matches!(
        SVD3::decompose_checked(mat3(&a), 0, 1e-12),
        Err(SpectralError::InvalidOptions)
    ));
}

#[test]
fn f32_reports_its_working_precision_instead_of_promising_impossible_accuracy() {
    let a = Mat3::from_cols(
        XYZ::new(2_f32, 0.3, 0.1),
        XYZ::new(0.1, 1.0, 0.2),
        XYZ::new(0.2, 0.4, 3.0),
    );
    let (s, report) = SVD3::decompose_checked(a, 64, 1e-12).unwrap();
    assert_eq!(report.requested_relative_tolerance, 1e-12);
    assert_eq!(report.effective_relative_tolerance, 8.0 * f32::EPSILON);
    let gram = s.u.transpose() * s.u;
    for (actual, expected) in [
        gram.x_axis.x,
        gram.x_axis.y,
        gram.x_axis.z,
        gram.y_axis.x,
        gram.y_axis.y,
        gram.y_axis.z,
        gram.z_axis.x,
        gram.z_axis.y,
        gram.z_axis.z,
    ]
    .into_iter()
    .zip([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
    {
        close(actual as f64, expected, 2e-5);
    }
}

#[test]
fn unrepresentable_spectrum_and_dynamic_range_fail_explicitly() {
    let overflow = mat3(&[1e308; 9]);
    assert!(matches!(
        SVD3::decompose_checked(overflow, 64, 1e-12),
        Err(SpectralError::NumericalRange)
    ));
    let range = mat3(&[1e308, 0.0, 0.0, 0.0, 1e-308, 0.0, 0.0, 0.0, 1.0]);
    assert!(matches!(
        SVD3::decompose_checked(range, 64, 1e-12),
        Err(SpectralError::NumericalRange)
    ));
}
