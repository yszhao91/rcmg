//! 2×2布局适配必须保有符号谱、配对、残差和原核失败状态。
use rcmg_core::{Mat2, XY};
use rcmg_linalg::{Eigen2, SpectralError};

#[test]
fn signed_saddle_spectrum_preserves_pairs_and_residual_across_scales() {
    for scale in [1e-100_f64, 1., 1e100] {
        let matrix = Mat2::from_cols(XY::new(0., scale), XY::new(scale, 0.));
        let (spectrum, report) = Eigen2::try_new_symmetric(matrix, 16, 1e-14).unwrap();
        assert!(report.converged);
        let spectrum = spectrum.sort_descending();
        for (value, vector, expected) in [
            (spectrum.eigenvalues.x, spectrum.eigenvectors.x_axis, 1.),
            (spectrum.eigenvalues.y, spectrum.eigenvectors.y_axis, -1.),
        ] {
            assert!((value / scale - expected).abs() < 1e-13);
            assert!((vector.x * vector.x + vector.y * vector.y - 1.).abs() < 1e-13);
            // 独立应用[[0,1],[1,0]]，不使用被测谱重建/矩阵乘法。
            assert!((vector.y - (value / scale) * vector.x).abs() < 1e-13);
            assert!((vector.x - (value / scale) * vector.y).abs() < 1e-13);
        }
    }
}

#[test]
fn repeated_and_zero_spectra_return_an_orthonormal_basis() {
    for value in [0_f32, 3.] {
        let matrix = Mat2::from_cols(XY::new(value, 0.), XY::new(0., value));
        let (spectrum, report) = Eigen2::try_new_symmetric(matrix, 8, 1e-6).unwrap();
        assert!(report.converged);
        assert_eq!(spectrum.eigenvalues, XY::new(value, value));
        let a = spectrum.eigenvectors.x_axis;
        let b = spectrum.eigenvectors.y_axis;
        assert!((a.x * a.x + a.y * a.y - 1.).abs() < 1e-6);
        assert!((b.x * b.x + b.y * b.y - 1.).abs() < 1e-6);
        assert!((a.x * b.x + a.y * b.y).abs() < 1e-6);
    }
}

#[test]
fn invalid_or_nonsymmetric_input_keeps_the_common_error_contract() {
    let matrix = Mat2::from_cols(XY::new(1_f64, 0.), XY::new(0., 2.));
    assert!(matches!(
        Eigen2::try_new_symmetric(matrix, 0, 1e-12),
        Err(SpectralError::InvalidOptions)
    ));
    assert!(matches!(
        Eigen2::try_new_symmetric(matrix, 8, 0.),
        Err(SpectralError::InvalidOptions)
    ));
    let nonsymmetric = Mat2::from_cols(XY::new(1_f64, 0.), XY::new(1., 2.));
    assert!(matches!(
        Eigen2::try_new_symmetric(nonsymmetric, 8, 1e-12),
        Err(SpectralError::NotSymmetric)
    ));
    let nonfinite = Mat2::from_cols(XY::new(f64::NAN, 0.), XY::new(0., 2.));
    assert!(matches!(
        Eigen2::try_new_symmetric(nonfinite, 8, 1e-12),
        Err(SpectralError::NonFiniteInput)
    ));
}
