use super::*;
use rcmg_curve::NurbsCurve;
use rcmg_surface::{CylindricalSurface, PlaneSurface};
use rcmg_topo::SurfaceGeometry;

#[test]
fn recovered_endpoints_keep_curve_extrusion_parameter_semantics() {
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
    let surface = FaceParameterization::from_geometry(&geometry)
        .expect("圆弧拉伸应建立原始面参数化");
    let start = XYZ::new(13.125, 0.0, 0.0);
    let end = XYZ::new(13.125, 0.0, 12.0);
    let curve = CurveGeometry::Line { start, end };

    let pcurve = projected_pcurve_with_endpoints_parameterized(
        &curve,
        (0.0, 1.0),
        surface,
        ProjectionEndpointAnchor {
            point: start,
            surface_parameter: None,
        },
        ProjectionEndpointAnchor {
            point: end,
            surface_parameter: None,
        },
        1.0e-5,
        IntersectionMaterializeOptions::default(),
    )
    .expect("最终开放链 p-curve 不应退化为圆柱物理轴向参数");

    let start_uv = pcurve.evaluate(0.0).unwrap();
    let end_uv = pcurve.evaluate(1.0).unwrap();
    assert!(start_uv[1].abs() <= 1.0e-6);
    assert!((end_uv[1] - 1.0).abs() <= 1.0e-6);
}

#[test]
fn nurbs_extrusion_generator_line_uses_certified_affine_pcurve() {
    let generator_x = -41.496548;
    let generator_y = 11.738919;
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Nurbs(NurbsCurve::new(
            alloc::vec![
                XYZ::new(generator_x, generator_y, 0.0),
                XYZ::new(-40.0, 10.0, 0.0),
                XYZ::new(-38.0, 12.0, 0.0),
            ],
            alloc::vec![1.0, 1.0, 1.0],
            alloc::vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
        )),
        direction: XYZ::new(0.0, 0.0, 12.0),
    };
    let surface = FaceParameterization::from_geometry(&geometry)
        .expect("NURBS 拉伸面应建立原始参数化");
    let curve = CurveGeometry::Nurbs(NurbsCurve::new(
        alloc::vec![
            XYZ::new(generator_x, generator_y, -1.0e-5),
            XYZ::new(generator_x, generator_y, 11.999999),
        ],
        alloc::vec![1.0, 1.0],
        alloc::vec![0.0, 0.0, 1.0, 1.0],
        1,
    ));

    let pcurve = projected_pcurve_parameterized(
        &curve,
        (0.0, 1.0),
        surface,
        IntersectionMaterializeOptions::default(),
    )
    .expect("拉伸生成线必须使用解析 p-curve，不得耗尽自适应细分深度");

    let ParametricCurve2D::Line { direction, .. } = pcurve else {
        panic!("拉伸生成线必须保留为仿射参数线");
    };
    assert!(direction[0].abs() <= f32::EPSILON);
    for parameter in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let uv = pcurve.evaluate(parameter).unwrap();
        let expected = rcmg_topo::evaluate_curve(&curve, parameter);
        assert!((surface.evaluate(uv) - expected).length() <= 1.0e-4);
    }
}

    #[test]
    fn projected_pcurve_anchors_a_recovered_topology_endpoint_with_certificate() {
        let curve = CurveGeometry::Line {
            start: XYZ::new(0.0, 0.0, 0.0),
            end: XYZ::new(1.0, 0.0, 0.0),
        };
        let options = IntersectionMaterializeOptions {
            parameter_tolerance: 1.0e-6,
            surface_tolerance: 1.0e-6,
            ..IntersectionMaterializeOptions::default()
        };
        let anchored_end = XYZ::new(1.0 + 7.0e-5, 0.0, 0.0);
        let pcurve = projected_pcurve_with_endpoints(
            &curve,
            (0.0, 1.0),
            ExactAnalyticSurface::Plane(PlaneSurface::new(
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            )),
            XYZ::new(0.0, 0.0, 0.0),
            anchored_end,
            1.0e-4,
            options,
        )
        .expect("边界恢复预算内的交线端点应完成参数锚定");

        assert_eq!(pcurve.evaluate(1.0).unwrap(), [anchored_end.x, 0.0]);
        let ParametricCurve2D::AdaptivePolyline { max_deviation, .. } = pcurve else {
            panic!("发生端点恢复后必须携带自适应误差证书");
        };
        assert!(max_deviation >= (anchored_end.x - 1.0).abs());
    }

    #[test]
    fn planar_loft_rail_uses_certified_adaptive_projection() {
        let curve = CurveGeometry::LoftRail {
            section_points: alloc::vec![
                XYZ::new(2.0, 0.0, 0.0),
                XYZ::new(3.0, 0.0, 4.0),
                XYZ::new(4.0, 0.0, 8.0),
            ],
            closed: false,
            smooth: false,
        };
        let pcurve = projected_pcurve(
            &curve,
            (0.0, 1.0),
            ExactAnalyticSurface::Plane(PlaneSurface::new(
                XYZ::new(2.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 0.0, 1.0),
            )),
            IntersectionMaterializeOptions::default(),
        )
        .expect("严格共面的 LoftRail 应由通用投影器生成 p-curve");

        assert_eq!(pcurve.evaluate(0.0).unwrap(), [0.0, 0.0]);
        assert_eq!(pcurve.evaluate(1.0).unwrap(), [2.0, 8.0]);
        assert!(matches!(pcurve, ParametricCurve2D::AdaptivePolyline { .. }));
    }

    #[test]
    fn planar_projection_rejects_loft_rail_outside_surface_tolerance() {
        let curve = CurveGeometry::LoftRail {
            section_points: alloc::vec![
                XYZ::new(2.0, 1.0e-3, 0.0),
                XYZ::new(3.0, 1.0e-3, 4.0),
                XYZ::new(4.0, 1.0e-3, 8.0),
            ],
            closed: false,
            smooth: false,
        };
        let options = IntersectionMaterializeOptions {
            surface_tolerance: 1.0e-6,
            ..IntersectionMaterializeOptions::default()
        };

        let error = projected_pcurve(
            &curve,
            (0.0, 1.0),
            ExactAnalyticSurface::Plane(PlaneSurface::new(
                XYZ::new(2.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 0.0, 1.0),
            )),
            options,
        )
        .expect_err("超出曲面容差的 LoftRail 必须被回代认证拒绝");
        assert!(matches!(
            error,
            IntersectionMaterializeError::ProjectionDiagnostic(diagnostic)
                if diagnostic.stage
                    == crate::exact_intersection_materialize::IntersectionProjectionStage::CurveSampleResidual
        ));
    }

    #[test]
    fn cylindrical_projection_accounts_for_large_coordinate_roundoff() {
        let curve = CurveGeometry::CircularArc {
            center: XYZ::new(76.0, 4.0, 8.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 4.0,
            start_angle: -core::f32::consts::FRAC_PI_2,
            end_angle: 0.0,
        };

        let pcurve = projected_pcurve(
            &curve,
            (-core::f32::consts::FRAC_PI_2, 0.0),
            ExactAnalyticSurface::Cylinder(CylindricalSurface::new(
                XYZ::new(76.0, 4.0, 0.0),
                XYZ::new(0.0, 0.0, 1.0),
                4.0,
            )),
            IntersectionMaterializeOptions::default(),
        )
        .expect("大坐标圆柱上的精确圆弧不应因 f32 舍入误差被拒绝");

        assert_eq!(pcurve.evaluate(0.0).unwrap(), [0.0, 8.0]);
    }

