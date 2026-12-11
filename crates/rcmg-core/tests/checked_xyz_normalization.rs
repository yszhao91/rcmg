//! 独立比例oracle：非零向量的方向不应随可表示尺度改变。
use rcmg_core::{Vec3, XYZ};

#[test]
fn f32_finite_nonzero_scales_keep_the_same_direction() {
    for scale in [f32::from_bits(1), 1e-30, 1e-10, 1., 1e30, f32::MAX / 2.] {
        let v = XYZ::new(scale, 2. * scale, 2. * scale);
        let unit = v
            .try_normalize()
            .expect("Finite nonzero direction must exist");
        for (actual, expected) in
            [unit.x, unit.y, unit.z]
                .into_iter()
                .zip([1. / 3., 2. / 3., 2. / 3.])
        {
            assert!((actual - expected).abs() < 3e-7, "{scale:?}: {unit:?}");
        }
        let semantic = Vec3::from_xyz(v).try_normalize().unwrap();
        assert_eq!(
            [semantic.x(), semantic.y(), semantic.z()],
            [unit.x, unit.y, unit.z]
        );
    }
}

#[test]
fn f64_finite_nonzero_scales_keep_the_same_direction() {
    for scale in [f64::from_bits(1), 1e-300, 1e-20, 1., 1e200, f64::MAX / 2.] {
        let v = XYZ::new(scale, 2. * scale, 2. * scale);
        let unit = v
            .try_normalize()
            .expect("Finite nonzero direction must exist");
        for (actual, expected) in
            [unit.x, unit.y, unit.z]
                .into_iter()
                .zip([1. / 3., 2. / 3., 2. / 3.])
        {
            assert!((actual - expected).abs() < 3e-15, "{scale:?}: {unit:?}");
        }
    }
}

#[test]
fn nonfinite_and_zero_do_not_return_an_invalid_success() {
    assert!(XYZ::<f64>::ZERO.try_normalize().is_none());
    for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for v in [
            XYZ::new(bad, 1., 0.),
            XYZ::new(0., bad, 1.),
            XYZ::new(1., 0., bad),
        ] {
            assert!(v.try_normalize().is_none(), "{v:?}");
            assert_eq!(v.normalize_or_zero(), XYZ::ZERO);
        }
    }
    assert_eq!(XYZ::new(1e-200_f64, 0., 0.).normalize_or_zero(), XYZ::X);
}
