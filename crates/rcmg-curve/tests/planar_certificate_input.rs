//! 非法来源不能因XY恰好恒定而获得几何证书。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

#[test]
fn planar_certificate_rejects_nonfinite_source_z_even_when_xy_is_constant() {
    let curve = ParametricCurve::<f32>::Line {
        start: XYZ::new(1.0, 2.0, f32::NAN),
        end: XYZ::new(1.0, 2.0, 3.0),
    };
    assert!(!curve.is_valid());
    assert_eq!(curve.planar_interval_is_degenerate((0.0, 1.0), 1e-4), None);
}
