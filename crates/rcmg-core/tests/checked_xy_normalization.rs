//! 原二维数据/语义向量共用原生准入，不因尺度改为零或无效成功。
use rcmg_core::{Vec2, XY};
#[test]
fn f32_nonzero_scales_preserve_direction() {
    for scale in [f32::from_bits(1), 1e-30, 1., 1e30, f32::MAX / 2.] {
        let v = XY::new(scale, 2. * scale);
        let unit = v.try_normalize().unwrap();
        assert!((unit.x - 1. / 5_f32.sqrt()).abs() < 3e-7);
        assert!((unit.y - 2. / 5_f32.sqrt()).abs() < 3e-7);
        let semantic = Vec2::from_xy(v).try_normalize().unwrap();
        assert_eq!([semantic.x(), semantic.y()], [unit.x, unit.y]);
    }
}
#[test]
fn f64_nonzero_scales_preserve_direction() {
    for scale in [f64::from_bits(1), 1e-300, 1., 1e300, f64::MAX / 2.] {
        let unit = XY::new(scale, 2. * scale).try_normalize().unwrap();
        assert!((unit.x - 1. / 5_f64.sqrt()).abs() < 3e-15);
        assert!((unit.y - 2. / 5_f64.sqrt()).abs() < 3e-15);
    }
}
#[test]
fn zero_and_nonfinite_are_not_directions() {
    assert!(XY::<f64>::ZERO.try_normalize().is_none());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(XY::new(bad, 1.).try_normalize().is_none());
        assert!(XY::new(1., bad).try_normalize().is_none());
    }
}
