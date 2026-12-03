use rcmg_core::XYZ;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::{CurveGeometry, ParametricCurve2D, SurfaceGeometry};

use super::*;

#[test]
fn full_circle_on_translated_circular_extrusion_has_affine_pcurve() {
    let range = (-core::f32::consts::FRAC_PI_2, core::f32::consts::PI * 1.5);
    let profile = circle(XYZ::new(0.0, 0.0, -12.6), range);
    let surface_geometry = SurfaceGeometry::CurveExtrusion {
        profile: profile.clone(),
        direction: XYZ::new(0.0, 0.0, 24.6),
    };
    let intersection = circle(XYZ::new(0.0, 0.0, 12.0), range);
    let pcurve = project_isoparametric_circle(
        &intersection,
        range,
        FaceParameterization::from_geometry(&surface_geometry).unwrap(),
        IntersectionMaterializeOptions::default(),
    )
    .expect("同轴完整圆必须生成解析等参 p-curve");

    assert!(matches!(pcurve, ParametricCurve2D::Line { .. }));
    let middle = pcurve.evaluate(0.0).unwrap();
    assert!(middle[0].abs() <= 1.0e-5);
    assert!((middle[1] - 1.0).abs() <= 1.0e-5);
}

#[test]
fn full_circle_on_native_cylinder_has_affine_pcurve() {
    let range = (-core::f32::consts::FRAC_PI_2, core::f32::consts::PI * 1.5);
    let surface_geometry = SurfaceGeometry::Cylinder(CylindricalSurface::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        6.0,
    ));
    let intersection = circle(XYZ::new(0.0, 0.0, 12.0), range);
    let pcurve = project_isoparametric_circle(
        &intersection,
        range,
        FaceParameterization::from_geometry(&surface_geometry).unwrap(),
        IntersectionMaterializeOptions::default(),
    )
    .expect("原生圆柱等高完整圆必须生成解析 p-curve");

    let middle = pcurve.evaluate(0.0).unwrap();
    assert!(middle[0].abs() <= 1.0e-5);
    assert!((middle[1] - 12.0).abs() <= 1.0e-5);
}

fn circle(center: XYZ<f32>, range: (f32, f32)) -> CurveGeometry {
    CurveGeometry::CircularArc {
        center,
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 6.0,
        start_angle: range.0,
        end_angle: range.1,
    }
}

// 真实投影与端点锚定consumer使用同一系数入口。

#[test]
fn same_native_circle_support_keeps_bit_exact_angle_on_every_quarter_after_projection() {
    let declared = (0., core::f32::consts::TAU);
    let profile = circle(XYZ::ZERO, declared);
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile,
        direction: XYZ::new(0., 0., 1.),
    };
    let surface = FaceParameterization::from_geometry(&geometry).unwrap();
    let curve = circle(XYZ::new(0., 0., 1.5), declared);
    let angles = [
        0.,
        core::f32::consts::FRAC_PI_2,
        core::f32::consts::PI,
        core::f32::consts::FRAC_PI_2 * 3.,
        core::f32::consts::TAU,
    ];
    for pair in angles.windows(2) {
        let range = (pair[0], pair[1]);
        let projected = crate::exact_intersection_pcurve::projected_pcurve_parameterized(
            &curve,
            range,
            surface,
            IntersectionMaterializeOptions::default(),
        )
        .unwrap();
        assert_eq!(
            projected,
            ParametricCurve2D::Line {
                origin: [0., 1.5],
                direction: [1., 0.]
            }
        );
        let start = rcmg_topo::evaluate_curve(&curve, range.0);
        let end = rcmg_topo::evaluate_curve(&curve, range.1);
        let anchored =
            crate::exact_intersection_pcurve::projected_pcurve_with_endpoints_parameterized(
                &curve,
                range,
                surface,
                crate::exact_intersection_pcurve::ProjectionEndpointAnchor {
                    point: start,
                    surface_parameter: None,
                },
                crate::exact_intersection_pcurve::ProjectionEndpointAnchor {
                    point: end,
                    surface_parameter: None,
                },
                1e-5,
                IntersectionMaterializeOptions::default(),
            )
            .unwrap();
        assert_eq!(
            anchored, projected,
            "原真实端点锚定consumer不能把确证恒等u拟合回近似"
        );
    }
}

#[test]
fn translated_scaled_mirrored_and_oblique_extrusion_use_one_constant_translation_certificate() {
    let declared = (0., core::f32::consts::TAU);
    for (base, d, v) in [
        (XYZ::ZERO, XYZ::new(0., 0., 0.5), 3.),
        (XYZ::new(32., -16., 8.), XYZ::new(0., 0., -2.), 0.25),
        (XYZ::ZERO, XYZ::new(0.5, 0., 1.), 2.),
    ] {
        let profile = circle(base, declared);
        let geometry = SurfaceGeometry::CurveExtrusion {
            profile,
            direction: d,
        };
        let curve = circle(base + d * v, declared);
        assert_eq!(
            exact_extrusion_circle(
                &curve,
                declared,
                FaceParameterization::from_geometry(&geometry).unwrap(),
                1e-5
            ),
            Some(ParametricCurve2D::Line {
                origin: [0., v],
                direction: [1., 0.]
            })
        );
    }
}

#[test]
fn phase_radius_center_or_invalid_geometry_cannot_claim_same_support_identity() {
    let declared = (0., core::f32::consts::TAU);
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile: circle(XYZ::ZERO, declared),
        direction: XYZ::new(0., 0., 1.),
    };
    let surface = FaceParameterization::from_geometry(&geometry).unwrap();
    let original = circle(XYZ::new(0., 0., 1.5), declared);
    for changed in [
        circle(XYZ::new(0.125, 0., 1.5), declared),
        circle(XYZ::new(f32::NAN, 0., 1.5), declared),
        {
            let mut c = original.clone();
            let CurveGeometry::CircularArc { normal, .. } = &mut c else {
                unreachable!()
            };
            *normal = XYZ::new(0., 0., -1.);
            c
        },
        {
            let mut c = original.clone();
            let CurveGeometry::CircularArc { radius, .. } = &mut c else {
                unreachable!()
            };
            *radius = 5.;
            c
        },
        {
            let mut c = original.clone();
            let CurveGeometry::CircularArc {
                reference_direction,
                ..
            } = &mut c
            else {
                unreachable!()
            };
            *reference_direction = XYZ::new(0., 1., 0.);
            c
        },
    ] {
        assert!(exact_extrusion_circle(&changed, declared, surface, 1e-5).is_none());
    }
    for t in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(exact_extrusion_circle(&original, declared, surface, t).is_none());
    }
    assert!(
        project_isoparametric_circle(
            &original,
            (0., core::f32::consts::TAU * 2.),
            surface,
            IntersectionMaterializeOptions::default()
        )
        .is_none()
    );
}

#[test]
fn actual_difference_trim_keeps_native_angle_and_rejects_uncovered_domain() {
    let range = (core::f32::consts::PI, core::f32::consts::FRAC_PI_2 * 3.);
    let mut profile = circle(XYZ::new(0., 0., 1.), (0., core::f32::consts::TAU));
    let CurveGeometry::CircularArc { radius, .. } = &mut profile else {
        unreachable!()
    };
    *radius = 2.;
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile,
        direction: XYZ::new(0., 0., 0.5),
    };
    let surface = FaceParameterization::from_geometry(&geometry).unwrap();
    let mut trim = circle(XYZ::new(0., 0., 1.25), range);
    let CurveGeometry::CircularArc { radius, .. } = &mut trim else {
        unreachable!()
    };
    *radius = 2.;
    assert_eq!(
        project_isoparametric_circle(
            &trim,
            range,
            surface,
            IntersectionMaterializeOptions::default()
        ),
        Some(ParametricCurve2D::Line {
            origin: [0., 0.5],
            direction: [1., 0.]
        })
    );
    assert_eq!(
        exact_extrusion_circle(&trim, (range.1, range.0), surface, 1e-5),
        Some(ParametricCurve2D::Line {
            origin: [0., 0.5],
            direction: [1., 0.]
        })
    );
    let anchor = |t| crate::exact_intersection_pcurve::ProjectionEndpointAnchor {
        point: rcmg_topo::evaluate_curve(&trim, t),
        surface_parameter: None,
    };
    assert_eq!(
        crate::exact_intersection_pcurve::projected_pcurve_with_endpoints_parameterized(
            &trim,
            range,
            surface,
            anchor(range.0),
            anchor(range.1),
            1e-5,
            IntersectionMaterializeOptions::default(),
        )
        .unwrap(),
        ParametricCurve2D::Line {
            origin: [0., 0.5],
            direction: [1., 0.]
        }
    );
    for uncovered in [
        (0., range.1),
        (range.0, core::f32::consts::TAU),
        (f32::NAN, range.1),
    ] {
        assert!(exact_extrusion_circle(&trim, uncovered, surface, 1e-5).is_none());
    }
}
