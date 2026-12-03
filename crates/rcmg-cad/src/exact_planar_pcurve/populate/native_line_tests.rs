//! 原Line/native与stored端口的容差内偏差，不得经Plane恢复变成Codec拒绝的折线。
use super::*;
use crate::api::modeling::direct::{
    DirectBodyPlane, DirectBodySource, PlanarFaceRequest, create_planar_face,
};
use rcmg_mesh::CertifiedF32Boundary;
use rcmg_topo::SurfaceGeometry;

fn fixture(axes: [[f32; 3]; 2], gap: f32) -> (BRepTopology, f32) {
    let mut next = 0;
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0., 0., 0.],
                u_axis: axes[0],
                v_axis: axes[1],
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut || {
            next += 1;
            alloc::format!("native_line_{next}")
        },
    )
    .unwrap();
    let mut topology = source.to_brep().unwrap().topology;
    topology.vertices[0].point.y += gap;
    (topology, source.tolerance)
}

fn populate(topology: &mut BRepTopology, tolerance: f32) -> Result<(), PlanarPCurveError> {
    let SurfaceGeometry::Plane(plane) = topology.faces[0].surface else {
        panic!()
    };
    topology.pcurves.clear();
    populate_planar_face_pcurves_with_boundary::<CertifiedF32Boundary>(
        topology,
        FaceId(0),
        plane.origin,
        plane.u_axis,
        plane.v_axis,
        tolerance,
    )
}

fn admitted_source(topology: &BRepTopology, tolerance: f32) -> DirectBodySource {
    let mut next = 0;
    let source = DirectBodySource::from_analytic_brep(topology, tolerance, &mut || {
        next += 1;
        alloc::format!("admission_{next}")
    })
    .unwrap();
    source.to_brep().unwrap();
    source
}

#[test]
fn native_line_type_and_world_endpoint_contract_survive_plane_recovery() {
    for axes in [
        [[1., 0., 0.], [0., 1., 0.]],
        [[2., 0., 0.], [0., 3., 0.]],
        [[-2., 0., 0.], [0., 3., 0.]],
        [[2., 0., 0.], [1., 3., 0.]],
    ] {
        let (mut topology, tolerance) = fixture(axes, 1e-6);
        let before = admitted_source(&topology, tolerance);
        populate(&mut topology, tolerance).unwrap();
        assert!(
            topology
                .pcurves
                .iter()
                .all(|p| matches!(p.curve, ParametricCurve2D::Line { .. }))
        );
        let after = admitted_source(&topology, tolerance);
        assert_eq!(
            after.vertices, before.vertices,
            "不能为迎合pcurve移动作者端口"
        );
        assert_eq!(after.edges, before.edges, "原native载体/区间不变");
    }
}

#[test]
fn non_unit_frame_does_not_turn_world_endpoint_error_into_small_uv_error() {
    // 4e-5世界偏差在V轴128的参数域仅3.125e-7；仍必须按原1e-5世界合同拒绝。
    let (mut topology, tolerance) = fixture([[2., 0., 0.], [0., 128., 0.]], 4e-5);
    assert_eq!(
        populate(&mut topology, tolerance),
        Err(PlanarPCurveError::EndpointMismatch)
    );
}

#[test]
fn large_native_parameter_roundoff_cannot_hide_wrong_world_line_coefficients() {
    let (mut topology, tolerance) = fixture([[128., 0., 0.], [0., 128., 0.]], 0.);
    let base = 1_073_741_824_f32;
    for vertex in &mut topology.vertices {
        vertex.point.x += base;
    }
    for edge in &mut topology.edges {
        let CurveGeometry::Line { start, end } = &mut edge.curve else {
            panic!()
        };
        start.x += base;
        end.x += base;
    }
    topology.faces[0].surface = SurfaceGeometry::Plane(rcmg_surface::PlaneSurface::new(
        XYZ::new(base, 0., 0.),
        XYZ::new(128., 0., 0.),
        XYZ::new(0., 128., 0.),
    ));
    topology.edges[0].curve = CurveGeometry::Line {
        start: XYZ::new(3., 0., 0.),
        end: XYZ::new(4., 0., 0.),
    };
    topology.edges[0].parameter_range = (base, base + 128.);
    // f32端点求值把3吞掉；精确系数的原native轨迹是t+3，投影生成的UV轨迹却是t。
    // 原世界端点点距门看不出，必须由公共整段关系核拒绝这3个来源长度单位的残差。
    assert_eq!(
        populate(&mut topology, tolerance),
        Err(PlanarPCurveError::EndpointMismatch)
    );
}
