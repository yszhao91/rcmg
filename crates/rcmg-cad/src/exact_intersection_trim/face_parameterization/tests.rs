use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

use super::FaceParameterization;

#[test]
fn circular_extrusion_keeps_normalized_axial_parameter() {
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc {
            center: XYZ::ZERO,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 13.125,
            start_angle: 0.0,
            end_angle: core::f32::consts::TAU,
        },
        direction: XYZ::new(0.0, 0.0, 12.0),
    };
    let parameterization =
        FaceParameterization::from_geometry(&geometry).expect("圆弧拉伸应可解析参数化");
    let point = XYZ::new(13.125 * 0.1_f32.cos(), 13.125 * 0.1_f32.sin(), 1.0);

    let uv = parameterization
        .project(point, 1.0e-6)
        .expect("拉伸圆柱点应可投影");

    assert!((uv[0] - 0.1).abs() <= 1.0e-6);
    assert!((uv[1] - 1.0 / 12.0).abs() <= 1.0e-6);
    assert!((parameterization.evaluate(uv) - point).length() <= 1.0e-5);

}
