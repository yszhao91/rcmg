//! 真实Geometry消费者：checked方向与Core原数据/数值准入一致。
use rcmg_core::XYZ;
use rcmg_geometry::Direction3;
#[test]
fn direction_constructor_reuses_native_f64_scale_and_rejects_nonfinite() {
    for scale in [f64::from_bits(1), 1e-250, 1., 1e250, f64::MAX / 2.] {
        let v = XYZ::new(scale, 2. * scale, 2. * scale);
        let direction = Direction3::try_from_vec(v).unwrap();
        assert_eq!(direction.as_vec(), v.try_normalize().unwrap());
        assert!((direction.x() - 1. / 3.).abs() < 3e-15);
    }
    for v in [
        XYZ::ZERO,
        XYZ::new(f64::NAN, 0., 1.),
        XYZ::new(0., f64::INFINITY, 1.),
    ] {
        assert!(Direction3::try_from_vec(v).is_none());
    }
}
