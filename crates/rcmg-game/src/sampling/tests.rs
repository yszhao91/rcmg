use super::*;
extern crate alloc;
use alloc::vec::Vec;
use rcmg_stats::low_discrepancy::{halton2, hammersley2, hammersley_hemisphere};

#[test]
fn test_stratified_2d() {
    let samples = stratified::sample_2d(10.0, 10.0, 4, 4, 42);
    assert_eq!(samples.len(), 16);

    // 验证所有点都在范围内
    for &(x, y) in &samples {
        assert!((0.0..=10.0).contains(&x));
        assert!((0.0..=10.0).contains(&y));
    }
}

#[test]
fn test_blue_noise() {
    let samples = blue_noise::mitchell_best_candidate(10.0, 10.0, 20, 10, 42);
    assert_eq!(samples.len(), 20);
}

#[test]
fn test_halton_sequence() {
    let samples = (0..10).map(|i| halton2(i).unwrap()).collect::<Vec<_>>();
    assert_eq!(samples.len(), 10);

    // Halton 序列应该在 [0, 1] 范围内
    for p in &samples {
        assert!((0.0..1.0).contains(&p.x));
        assert!((0.0..1.0).contains(&p.y));
    }
}

#[test]
fn test_hammersley_sequence() {
    let samples = (0..10)
        .map(|i| hammersley2(i, 10).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(samples.len(), 10);
}

#[test]
fn test_hemisphere_sampling() {
    let samples: Vec<_> = (0..100)
        .map(|i| hammersley_hemisphere(i, 100).unwrap())
        .collect();
    assert_eq!(samples.len(), 100);

    // 验证所有点都在单位半球上
    for sample in &samples {
        assert!((sample.length() - 1.0).abs() < 1e-5);
        assert!(sample.z >= 0.0); // 半球
    }
}

#[test]
fn test_importance_sampling() {
    let sample = importance::cosine_weighted_hemisphere(0.5, 0.5);
    assert!((sample.length() - 1.0).abs() < 1e-5);
}
