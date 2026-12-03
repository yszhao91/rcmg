//! 解析 B-Rep 曲面规范化回归测试。

use rcmg_cad::ExactAnalyticSurface;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

#[test]
fn line_extrusion_is_recognized_as_its_equivalent_plane() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line {
            start: XYZ::new(-3.0, 2.0, 0.0),
            end: XYZ::new(5.0, 2.0, 0.0),
        },
        direction: XYZ::new(0.0, 0.0, 4.0),
    };
    let analytic =
        ExactAnalyticSurface::from_geometry(&surface).expect("直线拉伸面必须被规范化为解析平面");
    assert!(matches!(analytic, ExactAnalyticSurface::Plane(_)));
    assert_eq!(analytic.evaluate([0.25, 0.5]), XYZ::new(-1.0, 2.0, 2.0));
}

#[test]
fn degenerate_line_extrusion_is_not_misclassified_as_a_plane() {
    let point = XYZ::new(1.0, 2.0, 3.0);
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line {
            start: point,
            end: point,
        },
        direction: XYZ::new(0.0, 0.0, 1.0),
    };
    assert!(ExactAnalyticSurface::from_geometry(&surface).is_none());
}

#[test]
fn axial_circular_arc_extrusion_is_recognized_as_cylinder() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc {
            center: XYZ::new(1.0, 2.0, 3.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 2.0,
            start_angle: 0.0,
            end_angle: core::f32::consts::PI,
        },
        direction: XYZ::new(0.0, 0.0, 4.0),
    };
    let analytic =
        ExactAnalyticSurface::from_geometry(&surface).expect("轴向圆弧拉伸必须识别为圆柱面");
    let ExactAnalyticSurface::Cylinder(cylinder) = analytic else {
        panic!("轴向圆弧拉伸识别结果必须是圆柱面");
    };
    assert_eq!(cylinder.origin, XYZ::new(1.0, 2.0, 3.0));
    assert_eq!(cylinder.axis, XYZ::new(0.0, 0.0, 1.0));
    assert_eq!(cylinder.radius, 2.0);
}

#[test]
fn skew_circular_arc_extrusion_is_not_misclassified_as_cylinder() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc {
            center: XYZ::new(0.0, 0.0, 0.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 2.0,
            start_angle: 0.0,
            end_angle: core::f32::consts::PI,
        },
        direction: XYZ::new(1.0, 0.0, 4.0),
    };
    assert!(ExactAnalyticSurface::from_geometry(&surface).is_none());
}

#[test]
fn circular_arc_extrusion_projection_preserves_normalized_axial_parameter() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc {
            center: XYZ::new(1.0, 2.0, 3.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(0.0, 1.0, 0.0),
            radius: 2.0,
            start_angle: 0.0,
            end_angle: core::f32::consts::FRAC_PI_2,
        },
        direction: XYZ::new(0.0, 0.0, 8.0),
    };
    let (uv, normal) =
        ExactAnalyticSurface::project_geometry(&surface, XYZ::new(-1.0, 2.0, 7.0), 1.0e-6)
            .expect("圆弧拉伸点必须按原拓扑参数契约投影");
    assert!((uv[0] - core::f32::consts::FRAC_PI_2).abs() <= 1.0e-6);
    assert!((uv[1] - 0.5).abs() <= 1.0e-6);
    assert!((normal - XYZ::new(-1.0, 0.0, 0.0)).length() <= 1.0e-6);
}
