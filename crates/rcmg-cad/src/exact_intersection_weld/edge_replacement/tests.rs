use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

use crate::exact_intersection_trim::FaceParameterization;

#[test]
fn vertex_projection_uses_accumulated_vertex_error_budget() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(1.0, 0.0, 0.0),
        },
        direction: XYZ::new(0.0, 0.0, 1.0),
    };
    let parameterization =
        FaceParameterization::from_geometry(&surface).expect("直线拉伸面应可参数化");
    let point = XYZ::new(0.5, 5.0e-4, 0.25);
    assert!(parameterization.project(point, 1.0e-5).is_err());

    let tolerance = super::vertex_projection_tolerance(point, 6.4e-4, 1.0e-5)
        .expect("有限顶点误差应形成投影预算");
    let uv = parameterization
        .project(point, tolerance)
        .expect("顶点证书内的支撑面残差应允许投影");
    assert!((parameterization.evaluate(uv) - point).length() <= tolerance);
}

#[test]
fn certification_accepts_projected_anchor_but_rejects_stale_pcurve_endpoint() {
    let surface = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(1.0, 0.0, 0.0),
        },
        direction: XYZ::new(0.0, 0.0, 1.0),
    };
    let parameterization =
        FaceParameterization::from_geometry(&surface).expect("直线拉伸面应可参数化");
    let vertex = XYZ::new(0.5, 0.0, 0.25);
    let anchor = parameterization
        .project(vertex, 1.0e-5)
        .expect("曲面上的规范顶点应得到精确锚点");

    super::certify_anchor(parameterization, anchor, vertex, 0.0, 1.0e-5)
        .expect("投影锚点应通过曲面回代证书");
    assert!(
        super::certify_anchor(
            parameterization,
            [anchor[0], anchor[1] + 3.0e-4],
            vertex,
            0.0,
            1.0e-5,
        )
        .is_err(),
        "迁移前的陈旧 p-curve 端点不能冒充规范顶点锚点",
    );
}
