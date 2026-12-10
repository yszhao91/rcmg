
use super::*;

#[test]
fn test_normal_new() {
    let normal = Normal::new(0.0, 1.0);
    assert!(normal.is_some());
    let normal = normal.unwrap();
    assert_eq!(normal.mean, 0.0);
    assert_eq!(normal.std_dev, 1.0);
}

#[test]
fn test_normal_invalid() {
    let normal = Normal::new(0.0, -1.0);
    assert!(normal.is_none());
}

#[test]
fn test_normal_standard() {
    let normal = Normal::standard();
    assert_eq!(normal.mean, 0.0);
    assert_eq!(normal.std_dev, 1.0);
}

#[test]
fn test_normal_pdf() {
    let normal = Normal::standard();
    let pdf_at_mean = normal.pdf(0.0);
    assert!((pdf_at_mean - 0.3989).abs() < 0.001);
}

#[test]
fn test_normal_sample() {
    let normal = Normal::new(5.0, 2.0).unwrap();
    let sample = normal.sample(0.5, 0.5);
    assert!(sample.is_finite());
}

#[test]
fn test_uniform_new() {
    let uniform = Uniform::new(0.0, 1.0);
    assert!(uniform.is_some());
}

#[test]
fn test_uniform_invalid() {
    let uniform = Uniform::new(1.0, 0.0);
    assert!(uniform.is_none());
}

#[test]
fn test_uniform_pdf() {
    let uniform = Uniform::new(0.0, 2.0).unwrap();
    assert_eq!(uniform.pdf(1.0), 0.5);
    assert_eq!(uniform.pdf(3.0), 0.0);
}

#[test]
fn test_uniform_sample() {
    let uniform = Uniform::new(0.0, 10.0).unwrap();
    let sample = uniform.sample(0.5);
    assert_eq!(sample, 5.0);
}

#[test]
fn test_poisson_new() {
    let poisson = Poisson::new(3.0);
    assert!(poisson.is_some());
}

#[test]
fn test_poisson_invalid() {
    let poisson = Poisson::new(-1.0);
    assert!(poisson.is_none());
}

#[test]
fn test_poisson_pmf() {
    let poisson = Poisson::new(2.0).unwrap();
    let pmf = poisson.pmf(2);
    assert!((pmf - 0.2707).abs() < 0.001);
}

#[test]
fn test_poisson_sample() {
    let poisson = Poisson::new(3.0).unwrap();
    let samples = alloc::vec![0.9, 0.8, 0.7, 0.6, 0.5];
    let k = poisson.sample(&samples);
    assert!(k < 10);
}

#[test]
fn test_monte_carlo_integrate() {
    let samples = alloc::vec![0.1, 0.3, 0.5, 0.7, 0.9];
    let result = MonteCarlo::integrate(|x| x * x, 0.0, 1.0, &samples);
    assert!((result - 0.333).abs() < 0.1);
}

#[test]
fn test_monte_carlo_pi() {
    let samples = alloc::vec![(0.5, 0.5), (0.1, 0.1), (0.9, 0.9), (0.2, 0.8),];
    let pi = MonteCarlo::estimate_pi(&samples);
    assert!(pi > 0.0 && pi < 5.0);
}

#[test]
fn test_importance_sampling() {
    let samples = alloc::vec![0.1, 0.5, 0.9];
    let weights = alloc::vec![1.0, 1.0, 1.0];
    let result = ImportanceSampling::estimate(|x| x * x, |_| 1.0, &samples, &weights);
    assert!(result > 0.0);
}
