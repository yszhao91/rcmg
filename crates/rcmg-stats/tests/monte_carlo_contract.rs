use rcmg_core::XY;
use rcmg_stats::{EstimationError as Error, MonteCarlo};

#[test]
fn original_quarter_disk_fixture_and_f64_boundary_points() {
    let original = [
        XY::new(0.5_f32, 0.5),
        XY::new(0.1, 0.1),
        XY::new(0.9, 0.9),
        XY::new(0.2, 0.8),
    ];
    assert_eq!(MonteCarlo::estimate_pi(&original, 4), Ok(3.));
    let points = [
        XY::new(1_f64, 0.),
        XY::new(0., -1.),
        XY::new(-1., -1.),
        XY::new(0., 0.),
    ];
    assert_eq!(MonteCarlo::estimate_pi(&points, 4), Ok(3.));
    assert_eq!(points[1].y.to_bits(), (-1_f64).to_bits());
}
#[test]
fn empty_budget_and_nonfinite_domain_are_explicit_rejections() {
    assert_eq!(
        MonteCarlo::estimate_pi::<f64>(&[], 0),
        Err(Error::EmptySamples)
    );
    let p = [XY::new(0_f64, 0.)];
    assert_eq!(MonteCarlo::estimate_pi(&p, 0), Err(Error::SampleBudget));
    for x in [f64::NAN, f64::INFINITY, 1.01, -1.01] {
        assert_eq!(
            MonteCarlo::estimate_pi(&[p[0], XY::new(x, 0.)], 2),
            Err(Error::InvalidSample { index: 1 })
        );
    }
}
#[test]
fn cancellation_returns_no_partial_proportion() {
    let points = [XY::new(0_f64, 0.); 4];
    let mut polls = 0;
    assert_eq!(
        MonteCarlo::estimate_pi_with(&points, 4, || {
            polls += 1;
            polls == 2
        }),
        Err(Error::Cancelled)
    );
    assert_eq!(polls, 2);
}
#[test]
fn empty_and_full_counts_have_exact_analytic_proportions() {
    assert_eq!(MonteCarlo::estimate_pi(&[XY::new(1_f64, 1.); 4], 4), Ok(0.));
    assert_eq!(MonteCarlo::estimate_pi(&[XY::new(0_f64, 0.); 4], 4), Ok(4.));
    let mut p = vec![XY::new(1_f64, 1.); 64];
    for point in p.iter_mut().take(17) {
        *point = XY::new(0., 0.);
    }
    assert_eq!(MonteCarlo::estimate_pi(&p, 64), Ok(17. / 16.));
}
