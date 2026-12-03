//! 独立常量系数反例：f32重建相等不等于数学平移残差在预算内。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::SurfaceGeometry;

fn circle(center: XYZ<f32>, range: (f32, f32)) -> CurveGeometry {
    CurveGeometry::CircularArc {
        center,
        normal: XYZ::new(0., 0., 1.),
        reference_direction: XYZ::new(1., 0., 0.),
        radius: 6.,
        start_angle: range.0,
        end_angle: range.1,
    }
}

#[test]
fn rounded_center_equality_never_certifies_false_real_translation() {
    let base = XYZ::new(16777218., 16777216., 0.);
    let direction = XYZ::new(1., 1., 2.);
    let center = XYZ::new(16777220., 16777216., 2.);
    assert_eq!(base + direction, center, "负控必须确实骗过原f32点距零残差");
    // 这些整数在f64中完全精确，平方残差是独立字面系数oracle，无求交算法副本。
    let residual = [
        f64::from(base.x) + f64::from(direction.x) - f64::from(center.x),
        f64::from(base.y) + f64::from(direction.y) - f64::from(center.y),
        f64::from(base.z) + f64::from(direction.z) - f64::from(center.z),
    ];
    assert_eq!(residual.into_iter().map(|x| x * x).sum::<f64>(), 2.);
    let range = (0., core::f32::consts::TAU);
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile: circle(base, range),
        direction,
    };
    let surface = FaceParameterization::from_geometry(&geometry).unwrap();
    assert!(exact_extrusion_circle(&circle(center, range), range, surface, 1e-5).is_none());
    // 只否定新系数快路资格；原一般投影/回退契约没有被此测试改成另一套策略。
}

#[test]
fn real_center_translation_retains_actual_trim_and_mirrored_coefficients() {
    let full = (0., core::f32::consts::TAU);
    let trim = (core::f32::consts::PI, core::f32::consts::FRAC_PI_2 * 3.);
    for (base, direction, v) in [
        (XYZ::new(0., 0., 1.), XYZ::new(0., 0., 0.5), 0.5),
        (XYZ::new(32., -16., 8.), XYZ::new(0., 0., -2.), 0.25),
        (XYZ::ZERO, XYZ::new(0.5, 0., 1.), 2.),
    ] {
        let geometry = SurfaceGeometry::CurveExtrusion {
            profile: circle(base, full),
            direction,
        };
        let surface = FaceParameterization::from_geometry(&geometry).unwrap();
        let curve = circle(base + direction * v, trim);
        assert_eq!(
            exact_extrusion_circle(&curve, trim, surface, 1e-5),
            Some(ParametricCurve2D::Line {
                origin: [0., v],
                direction: [1., 0.]
            })
        );
        assert_eq!(
            exact_extrusion_circle(&curve, (trim.1, trim.0), surface, 1e-5),
            Some(ParametricCurve2D::Line {
                origin: [0., v],
                direction: [1., 0.]
            })
        );
    }
}
