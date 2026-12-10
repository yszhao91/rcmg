//! 公开序列、二维数字网、随机访问和耗尽边界；不只镜像Gray码递推实现。
use rcmg_stats::Sobol2;
#[test]
fn published_unscrambled_prefix_and_shift_are_exact() {
    let expected = [
        [0., 0.],
        [0.5, 0.5],
        [0.75, 0.25],
        [0.25, 0.75],
        [0.375, 0.375],
        [0.875, 0.875],
        [0.625, 0.125],
        [0.125, 0.625],
    ];
    for (actual, expected) in Sobol2::new().zip(expected) {
        assert_eq!([actual.x, actual.y], expected);
    }
    let shift = [0x12345678, 0xfedcba98];
    for (i, point) in Sobol2::with_digital_shift(shift).take(4096).enumerate() {
        assert_eq!(Some(point), Sobol2::point(i as u64, shift));
        assert!((0. ..1.).contains(&point.x) && (0. ..1.).contains(&point.y));
    }
}
#[test]
fn every_dyadic_rectangle_has_one_point_in_each_power_of_two_prefix() {
    for m in 0..=10 {
        for shift in [[0, 0], [0xaaaa5555, 0x12345678]] {
            for k in 0..=m {
                let (nx, ny) = (1_usize << k, 1_usize << (m - k));
                let mut occupied = vec![false; nx * ny];
                for point in Sobol2::with_digital_shift(shift).take(1 << m) {
                    let cell = (point.x * nx as f64) as usize * ny + (point.y * ny as f64) as usize;
                    assert!(!occupied[cell], "m={m}, k={k}");
                    occupied[cell] = true;
                }
                assert!(occupied.into_iter().all(|v| v));
            }
        }
    }
}
#[test]
fn largest_ordinal_is_finite_and_out_of_domain_is_rejected() {
    let last = Sobol2::point(u64::from(u32::MAX), [0, 0]).unwrap();
    assert!((0. ..1.).contains(&last.x) && (0. ..1.).contains(&last.y));
    assert!(Sobol2::point(1_u64 << 32, [0, 0]).is_none());
    assert!(Sobol2::point(u64::MAX, [0, 0]).is_none());
}
