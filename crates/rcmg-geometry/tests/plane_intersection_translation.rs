//! 两张平移平面的独立解析反例，不复刻公共核的线性方程求解。
use rcmg_core::XYZ;
use rcmg_geometry::{Plane, intersection::plane_plane};

#[test]
fn plane_intersection_respects_both_nonzero_offsets() {
    let first = Plane::new(XYZ::new(3.0, 0.0, 0.0), XYZ::X);
    let second = Plane::new(XYZ::new(0.0, 0.0, 4.0), XYZ::Z);
    let (origin, direction) = plane_plane(&first, &second).unwrap();
    for t in [-1e6_f32, -1.0, 0.0, 17.0, 1e6] {
        let point = origin + direction * t;
        assert!((point.x - 3.0).abs() < 1e-5, "x=3: {point:?}");
        assert!((point.z - 4.0).abs() < 1e-5, "z=4: {point:?}");
    }
    assert!((direction.length() - 1.0).abs() < 1e-6);
}
