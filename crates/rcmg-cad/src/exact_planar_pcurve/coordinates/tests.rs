//! 手算仿射坐标Oracle：不以新投影器自身求逆结果作期望值。
use super::*;
use crate::exact_planar_pcurve::{populate_planar_face_pcurves, project_planar_curve};
use rcmg_topo::{BRepTopology, OrientedEdge, SurfaceGeometry};

fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1.0e-5, "{actual} != {expected}");
}
fn near_uv(actual: [f32; 2], expected: [f32; 2]) {
    near(actual[0], expected[0]);
    near(actual[1], expected[1]);
}
fn origin() -> XYZ<f32> {
    XYZ::new(10.0, 20.0, 30.0)
}

#[test]
fn native_nonunit_skew_uv_and_unit_normal_match_independent_linear_equations() {
    // x=10+2u+v, y=20+3v。点(18,26,30)给v=2、u=3；旧normalize/dot不满足。
    let plane = PlaneSurface {
        origin: origin(),
        u_axis: XYZ::new(2.0, 0.0, 0.0),
        v_axis: XYZ::new(1.0, 3.0, 0.0),
    };
    let from_plane = PlanarCoordinates::try_new(plane, 1.0e-6).unwrap();
    let from_axes =
        PlanarCoordinates::try_from_axes(plane.origin, plane.u_axis, plane.v_axis, 1.0e-6).unwrap();
    for frame in [from_plane, from_axes] {
        near_uv(
            frame.project_point(XYZ::new(18.0, 26.0, 30.0)).unwrap(),
            [3.0, 2.0],
        );
        near_uv(frame.project_point(origin()).unwrap(), [0.0, 0.0]);
        near(frame.normal().x, 0.0);
        near(frame.normal().y, 0.0);
        near(frame.normal().z, 1.0);
    }
    assert_eq!(plane.u_axis, XYZ::new(2.0, 0.0, 0.0));
    assert_eq!(plane.v_axis, XYZ::new(1.0, 3.0, 0.0));
}

#[test]
fn skew_plane_rotated_in_three_dimensions_has_correct_uv_and_oriented_normal() {
    // U=(2,0,0), V=(1,3,4)，|U×V|=10，单位法向=(0,-.8,.6)。
    let frame = PlanarCoordinates::try_from_axes(
        origin(),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(1.0, 3.0, 4.0),
        1.0e-6,
    )
    .unwrap();
    near_uv(
        frame.project_point(XYZ::new(18.0, 26.0, 38.0)).unwrap(),
        [3.0, 2.0],
    );
    near(frame.normal().x, 0.0);
    near(frame.normal().y, -0.8);
    near(frame.normal().z, 0.6);
    let reversed = PlanarCoordinates::try_from_axes(
        origin(),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(1.0, -3.0, 0.0),
        1.0e-6,
    )
    .unwrap();
    near_uv(
        reversed.project_point(XYZ::new(18.0, 14.0, 30.0)).unwrap(),
        [3.0, 2.0],
    );
    near(reversed.normal().z, -1.0);
}

#[test]
fn invalid_frames_tolerances_and_off_plane_or_nonfinite_points_fail_explicitly() {
    let u = XYZ::new(2.0, 0.0, 0.0);
    let v = XYZ::new(1.0, 3.0, 0.0);
    for tolerance in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(matches!(
            PlanarCoordinates::try_from_axes(origin(), u, v, tolerance),
            Err(PlanarPCurveError::InvalidTolerance)
        ));
    }
    for invalid in [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(4.0, 0.0, 0.0),
        XYZ::new(f32::NAN, 1.0, 0.0),
        XYZ::new(0.0, f32::INFINITY, 0.0),
    ] {
        assert!(matches!(
            PlanarCoordinates::try_from_axes(origin(), u, invalid, 1.0e-6),
            Err(PlanarPCurveError::InvalidFrame)
        ));
    }
    assert!(
        PlanarCoordinates::try_from_axes(XYZ::new(f32::NAN, 20.0, 30.0), u, v, 1.0e-6).is_err()
    );
    let frame = PlanarCoordinates::try_from_axes(origin(), u, v, 1.0e-6).unwrap();
    for point in [
        XYZ::new(18.0, 26.0, 30.01),
        XYZ::new(f32::NAN, 26.0, 30.0),
        XYZ::new(18.0, f32::INFINITY, 30.0),
    ] {
        assert!(matches!(
            frame.project_point(point),
            Err(PlanarPCurveError::EdgeOffPlane)
        ));
    }
}

#[test]
fn parameter_budget_has_native_units_and_bounds_a_known_world_displacement() {
    let frame = PlanarCoordinates::try_from_axes(
        origin(),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(0.0, 3.0, 0.0),
        1.0e-3,
    )
    .unwrap();
    // 对偶基长度为1/2、1/3；Frobenius界sqrt(13)/6，单位是UV/世界长度。
    let expected = libm::sqrtf(13.0) / 6.0 * 1.0e-3;
    let budget = frame.parameter_tolerance().unwrap();
    assert!((budget - expected).abs() < 1.0e-9);
    let uv = frame.project_point(XYZ::new(10.001, 20.0, 30.0)).unwrap();
    assert!(uv[0].abs() < budget);
}

#[test]
fn small_native_axes_do_not_compare_an_area_cross_product_to_length_tolerance() {
    let frame = PlanarCoordinates::try_from_axes(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0e-3, 0.0, 0.0),
        XYZ::new(0.0, 2.0e-3, 0.0),
        1.0e-5,
    )
    .unwrap();
    near_uv(
        frame.project_point(XYZ::new(1.0e-3, 4.0e-3, 0.0)).unwrap(),
        [1.0, 2.0],
    );
    near(frame.normal().z, 1.0);
}

#[test]
fn populated_edges_and_projected_curves_share_native_uv_for_unit_scaled_and_skew_frames() {
    let cases = [
        (
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            [
                [10.0, 20.0, 30.0],
                [12.0, 20.0, 30.0],
                [12.0, 22.0, 30.0],
                [10.0, 22.0, 30.0],
            ],
        ),
        (
            XYZ::new(2.0, 0.0, 0.0),
            XYZ::new(0.0, 3.0, 0.0),
            [
                [10.0, 20.0, 30.0],
                [14.0, 20.0, 30.0],
                [14.0, 26.0, 30.0],
                [10.0, 26.0, 30.0],
            ],
        ),
        (
            XYZ::new(2.0, 0.0, 0.0),
            XYZ::new(1.0, 3.0, 0.0),
            [
                [10.0, 20.0, 30.0],
                [14.0, 20.0, 30.0],
                [16.0, 26.0, 30.0],
                [12.0, 26.0, 30.0],
            ],
        ),
    ];
    let uv = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
    for (u, v, points) in cases {
        let mut body = BRepTopology::new();
        let vertices = points.map(|p| body.add_vertex(XYZ::new(p[0], p[1], p[2])));
        let boundary = body.add_loop(true);
        for index in 0..4 {
            let next = (index + 1) % 4;
            let edge = body.add_edge(
                vertices[index],
                vertices[next],
                CurveGeometry::Line {
                    start: body.vertices[index].point,
                    end: body.vertices[next].point,
                },
                (0.0, 1.0),
            );
            body.loops[boundary.0].add_edge(OrientedEdge::forward(edge));
        }
        let plane = PlaneSurface {
            origin: origin(),
            u_axis: u,
            v_axis: v,
        };
        let face = body.add_face(SurfaceGeometry::Plane(plane), boundary);
        populate_planar_face_pcurves(&mut body, face, origin(), u, v, 1.0e-6).unwrap();
        for index in 0..4 {
            let curve =
                project_planar_curve(&body.edges[index].curve, (0.0, 1.0), plane, 1.0e-6).unwrap();
            let stored = &body.pcurve(face, boundary, index).unwrap().curve;
            near_uv(stored.evaluate(0.0).unwrap(), uv[index]);
            near_uv(stored.evaluate(1.0).unwrap(), uv[(index + 1) % 4]);
            assert_eq!(stored, &curve);
        }
    }
}
