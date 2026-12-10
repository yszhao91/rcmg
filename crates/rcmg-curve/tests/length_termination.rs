//! 弧长消费同一积分Owner；误差目标必须改变实际求值，失败不可伪装成长度。
use core::cell::Cell;
use rcmg_calculus::integrate::IntegrationError;
use rcmg_core::XYZ;
use rcmg_curve::{Curve, curve_length};
struct Parabola(Cell<usize>);
impl Curve<f64> for Parabola {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        XYZ::new(t, t * t, 0.)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        self.derivative(t).normalize()
    }
    fn derivative(&self, t: f64) -> XYZ<f64> {
        self.0.set(self.0.get() + 1);
        XYZ::new(1., 2. * t, 0.)
    }
    fn parameter_range(&self) -> (f64, f64) {
        (0., 1.)
    }
}
#[test]
fn tolerance_controls_real_work_and_errors_remain_explicit() {
    let curve = Parabola(Cell::new(0));
    let loose = curve_length(&curve, 0., 1., 1e-2).unwrap();
    let loose_work = curve.0.replace(0);
    let precise = curve_length(&curve, 0., 1., 1e-10).unwrap();
    assert!(curve.0.get() > loose_work);
    let exact = 0.5 * 5_f64.sqrt() + 0.25 * 2_f64.asinh();
    assert!((precise - exact).abs() < 1e-9);
    assert!((precise - exact).abs() < (loose - exact).abs());
    assert!((curve_length(&curve, 1., 0., 1e-10).unwrap() - exact).abs() < 1e-9);
    assert_eq!(
        curve_length(&curve, 0., 1., 0.).unwrap_err(),
        IntegrationError::InvalidInput
    );
}
