//! 同一原生数据在非单位、斜交及反射Frame中的点身份投影。
use super::*;

#[test]
fn point_boundary_native_uv_survives_scaled_skewed_mirrored_and_micro_frames() {
    for (u, v) in [
        (XYZ::new(2., 0., 0.), XYZ::new(1., 3., 0.)),
        (XYZ::new(-2., 0., 0.), XYZ::new(1., 3., 0.)),
        (XYZ::new(2e-8, 0., 0.), XYZ::new(1e-8, 3e-8, 0.)),
        (XYZ::new(2e20, 0., 0.), XYZ::new(1e20, 3e20, 0.)),
    ] {
        let (mut source, _) = with_collapsed_excursion(true);
        let world = |p: XYZ<f32>| u * p.x + v * p.y + XYZ::new(0., 0., p.z);
        for vertex in &mut source.vertices {
            vertex.point = world(vertex.point);
            vertex.tolerance *= f64::from(v.x).hypot(f64::from(v.y)).max(1.) as f32;
        }
        for edge in &mut source.edges {
            let CurveGeometry::Line { start, end } = &mut edge.curve else {
                panic!("夹具必须是原直线")
            };
            *start = world(*start);
            *end = world(*end);
        }
        for face in &mut source.faces {
            face.surface = SurfaceGeometry::Plane(PlaneSurface {
                origin: XYZ::ZERO,
                u_axis: u,
                v_axis: v,
            });
        }
        source.validate().unwrap();
        let records = project_face_inner_boundaries(&source, FaceId(0)).unwrap();
        let [
            ParameterInnerBoundary::DeclaredPoint {
                parameter_point,
                vertex_id: VertexId(1),
                ..
            },
        ] = records.as_slice()
        else {
            panic!("必须保留原点环身份")
        };
        // 原native点(1,0)经同一世界仿射重表达，UV应保持，不将非单位轴归一化。
        assert!(
            (parameter_point[0] - 1.).abs() < 1e-6 && parameter_point[1].abs() < 1e-6,
            "u={u:?},v={v:?},uv={parameter_point:?}"
        );
    }
}
