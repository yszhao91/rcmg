//! 原生斜Plane连续两笔含Writer级source往返；原UV投影/真实Vertex收据，不猜近点身份。
#![cfg(feature = "std")]
use rcmg_cad::api::kernel::surface::PlanarCoordinates;
use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

fn allocate() -> impl FnMut() -> String {
    let mut serial = 0;
    move || {
        serial += 1;
        format!("oblique_{serial}")
    }
}
fn plane() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [3., 5., 7.],
        u_axis: [1., 0., 0.5],
        v_axis: [0., 1., 0.25],
    }
}
fn xyz(p: [f32; 3]) -> XYZ<f32> {
    XYZ::new(p[0], p[1], p[2])
}
fn changed(result: DirectBodyLineEditResult) -> DirectBodyLineChange {
    match result {
        DirectBodyLineEditResult::Changed(c) => *c,
        _ => panic!("必须真实提交"),
    }
}

#[test]
fn root_native_skew_plane_keeps_the_real_endpoint_after_save_reopen_and_second_stroke() {
    let mut allocate = allocate();
    let empty =
        DirectBodySource::from_brep_with_roots(&BRepTopology::new(), 1e-5, &[], &mut allocate)
            .unwrap();
    let p = plane();
    let first = changed(
        insert_planar_root_line(
            &empty,
            DirectBodyRootLineRequest {
                plane: p,
                start: [0., 0.],
                end: [0.3, 0.7],
                endpoint_vertices: [None, None],
            },
            DirectBodyLineBudget::default(),
            &mut allocate,
        )
        .unwrap(),
    );
    assert_eq!(
        (
            first.source.vertices.len(),
            first.source.edges.len(),
            first.source.faces.len()
        ),
        (2, 1, 0)
    );
    let source: DirectBodySource =
        serde_json::from_slice(&serde_json::to_vec(&first.source).unwrap()).unwrap();
    assert_eq!(source, first.source);
    source.to_brep().unwrap();
    let old_id = &first.endpoint_vertices[1];
    let old_vertex = source
        .vertices
        .iter()
        .find(|v| &v.id == old_id)
        .unwrap()
        .clone();
    // UV必须取原公共投影器的当前表示，避免把旧请求UV往返差异误判为本次分组失败。
    let coordinates = PlanarCoordinates::try_from_axes(
        xyz(p.origin),
        xyz(p.u_axis),
        xyz(p.v_axis),
        source.tolerance,
    )
    .unwrap();
    let start = coordinates.project_point(xyz(old_vertex.position)).unwrap();
    let second = changed(
        insert_planar_root_line(
            &source,
            DirectBodyRootLineRequest {
                plane: p,
                start,
                end: [1.1, 1.3],
                endpoint_vertices: [Some(old_id), None],
            },
            DirectBodyLineBudget::default(),
            &mut allocate,
        )
        .unwrap(),
    );
    assert_eq!(
        (
            second.source.vertices.len(),
            second.source.edges.len(),
            second.source.faces.len()
        ),
        (3, 2, 0)
    );
    assert_eq!(&second.endpoint_vertices[0], old_id);
    for vertex in &source.vertices {
        assert_eq!(
            second.source.vertices.iter().find(|v| v.id == vertex.id),
            Some(vertex)
        );
    }
    for edge in &source.edges {
        assert_eq!(
            second.source.edges.iter().find(|v| v.id == edge.id),
            Some(edge)
        );
    }
    second.source.to_brep().unwrap();
    let encoded = serde_json::to_vec(&second.source).unwrap();
    assert_eq!(
        serde_json::from_slice::<DirectBodySource>(&encoded).unwrap(),
        second.source
    );
}

#[test]
fn rounded_native_evaluation_is_not_an_exact_real_plane_or_a_single_inverse_roundtrip() {
    let p = plane();
    let frame = [xyz(p.origin), xyz(p.u_axis), xyz(p.v_axis)];
    let uv = [0.3_f32, 0.7_f32];
    let point = frame[0] + frame[1] * uv[0] + frame[2] * uv[1];
    assert_eq!(
        [point.x, point.y, point.z].map(f32::to_bits),
        [1079194419, 1085695590, 1089103463]
    );
    assert_eq!(
        rcmg_geometry::plane_frame_relation::point_on_plane_support_f32(frame, point),
        Ok(false)
    );
    let coordinates = PlanarCoordinates::try_from_axes(frame[0], frame[1], frame[2], 1e-5).unwrap();
    let projected = coordinates.project_point(point).unwrap();
    let remapped = frame[0] + frame[1] * projected[0] + frame[2] * projected[1];
    assert_ne!(point, remapped, "单次逆投影不是完整的f32原生求值像域认证");
}
