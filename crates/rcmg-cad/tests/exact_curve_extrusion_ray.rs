//! 任意母线拉伸面的通用射线求交回归。

use rcmg_cad::{
    ExactRay3, ExactRaySurfaceError, ExactRaySurfaceOptions, intersect_ray_analytic_surface,
};
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

fn parabolic_extrusion() -> SurfaceGeometry {
    SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Nurbs(NurbsCurve::new(
            vec![
                XYZ::new(-1.0, 1.0, 0.0),
                XYZ::new(0.0, -1.0, 0.0),
                XYZ::new(1.0, 1.0, 0.0),
            ],
            vec![1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
        )),
        direction: XYZ::new(0.0, 0.0, 2.0),
    }
}

#[test]
fn nurbs_curve_extrusion_returns_all_transverse_and_tangent_hits() {
    let surface = parabolic_extrusion();
    let options = ExactRaySurfaceOptions::default();
    let transverse =
        ExactRay3::new(XYZ::new(-2.0, 0.25, 1.0), XYZ::new(1.0, 0.0, 0.0)).expect("测试射线有效");
    let hits = intersect_ray_analytic_surface(transverse, &surface, options)
        .expect("NURBS 母线拉伸面必须完成有界求交");
    assert_eq!(hits.len(), 2);
    assert!((hits[0].parameter - 1.5).abs() <= 2.0e-4);
    assert!((hits[0].uv[0] - 0.25).abs() <= 2.0e-4);
    assert!((hits[0].uv[1] - 0.5).abs() <= 2.0e-4);
    assert!((hits[1].parameter - 2.5).abs() <= 2.0e-4);
    assert!((hits[1].uv[0] - 0.75).abs() <= 2.0e-4);

    let tangent =
        ExactRay3::new(XYZ::new(-2.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0)).expect("测试射线有效");
    let tangent_hits = intersect_ray_analytic_surface(tangent, &surface, options)
        .expect("无符号变化的切触根也必须被隔离");
    assert_eq!(tangent_hits.len(), 1);
    assert!((tangent_hits[0].parameter - 2.0).abs() <= 2.0e-4);
    assert!((tangent_hits[0].uv[0] - 0.5).abs() <= 2.0e-4);
}

#[test]
fn ray_parallel_to_extrusion_reports_discrete_or_coincident_contract() {
    let surface = parabolic_extrusion();
    let coincident =
        ExactRay3::new(XYZ::new(0.0, 0.0, -1.0), XYZ::new(0.0, 0.0, 1.0)).expect("测试射线有效");
    assert_eq!(
        intersect_ray_analytic_surface(coincident, &surface, ExactRaySurfaceOptions::default()),
        Err(ExactRaySurfaceError::CoincidentRay)
    );

    let disjoint =
        ExactRay3::new(XYZ::new(3.0, 3.0, -1.0), XYZ::new(0.0, 0.0, 1.0)).expect("测试射线有效");
    assert!(
        intersect_ray_analytic_surface(disjoint, &surface, ExactRaySurfaceOptions::default())
            .expect("平行但分离的射线应稳定返回空集")
            .is_empty()
    );
}

#[test]
fn line_extrusion_returns_native_parameters_without_plane_round_trip() {
    let start = XYZ::new(-2.0, 1.0, -0.5);
    let end = XYZ::new(3.0, 4.0, -0.5);
    let extrusion = XYZ::new(1.0, -0.5, 12.0);
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line { start, end },
        direction: extrusion,
    };
    let expected_uv = [0.37, 0.42];
    let expected = start + (end - start) * expected_uv[0] + extrusion * expected_uv[1];
    let normal = (end - start).cross(extrusion).normalize();
    let ray = ExactRay3::new(expected + normal * 3.0, normal * -1.0).expect("测试射线有效");

    let hits = intersect_ray_analytic_surface(ray, &surface, ExactRaySurfaceOptions::default())
        .expect("线母线拉伸必须在原生参数域完成求交");

    assert_eq!(hits.len(), 1);
    assert!((hits[0].parameter - 3.0).abs() <= 1.0e-4);
    assert!((hits[0].uv[0] - expected_uv[0]).abs() <= 1.0e-4);
    assert!((hits[0].uv[1] - expected_uv[1]).abs() <= 1.0e-4);
}
