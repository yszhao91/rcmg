use super::*;
use alloc::vec;
use rcmg_core::XYZ;
use rcmg_linalg::GenericLinearSolveError;

#[test]
fn test_fit_bezier_least_squares() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    ];
    let result = fit_bezier_least_squares(&points, 3).unwrap();
    assert_eq!(result.control_points.len(), 4);
    assert!(result.error < 1.0);
}

#[test]
fn test_fit_interpolation() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let result = fit_interpolation(&points, 2).unwrap();
    assert_eq!(result.control_points.len(), 3);
    assert!(result.error < 0.01);
}

#[test]
fn test_chord_length_parameterization() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let parameters = common::prepare(&points, 1).unwrap().parameters;
    assert_eq!(parameters.len(), 3);
    assert_eq!(parameters[0], 0.0);
    assert_eq!(parameters[2], 1.0);
    assert!((parameters[1] - 0.5_f32).abs() < 0.01);
}

#[test]
fn test_bezier_basis() {
    let knots = basis::uniform_knots(3, 2);
    let values = basis::row(&knots, 2, 3, 0.5_f32);
    assert_eq!(values, vec![0.25, 0.5, 0.25]);
}

#[test]
fn singular_system_preserves_public_solver_error_instead_of_zero_controls() {
    let error = solve::vectors(&[vec![0.0_f64]], &[XYZ::new(1.0, 0.0, 0.0)]).unwrap_err();
    assert_eq!(
        error,
        FitError::LinearSolve(GenericLinearSolveError::RankDeficient { rank: 0 })
    );
}

#[test]
fn dense_dimensions_are_checked_before_allocation() {
    assert_eq!(
        common::check_size::<f64>(usize::MAX, 2, 1),
        Err(FitError::SizeOverflow)
    );
    assert_eq!(
        common::check_size::<f64>(1, usize::MAX, 1),
        Err(FitError::SizeOverflow)
    );
}
