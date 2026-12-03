//! 原native见证不等于外部cert；同Source范围/残差重核，原参数和Frame不被XYZ逆投影替代。
use super::*;
use crate::direct_body_source::*;
use alloc::format;
#[test]
fn source_native_edge_parameter_preserves_skew_large_offset_and_nonunit_carrier_range() {
    let mut n = 0;
    let mut allocate = || {
        n += 1;
        format!("native_{n}")
    };
    let empty = DirectBodySource::from_brep_with_roots(
        &rcmg_topo::BRepTopology::new(),
        1.0e-5,
        &[],
        &mut || panic!("空源不分配"),
    )
    .unwrap();
    let plane = DirectBodyPlane {
        origin: [131072., -65536., 32.],
        u_axis: [2., 0., 0.],
        v_axis: [1., 3., 0.],
    };
    let DirectBodyLineEditResult::Changed(first) = insert_planar_root_line(
        &empty,
        DirectBodyRootLineRequest {
            plane,
            start: [0., 0.],
            end: [4., 0.],
            endpoint_vertices: [None, None],
        },
        Budget::default(),
        &mut allocate,
    )
    .unwrap() else {
        panic!("原native首笔");
    };
    let mut source = first.source;
    let id = first.inserted_edges[0].clone();
    let edge = source.edges.iter_mut().find(|e| e.id == id).unwrap();
    // 受控原carrier为x=131064+4t，trim[2,4]；原顶点/同Frame UV不动。
    *edge.line_mut().unwrap() = DirectBodyLine {
        start: [131064., -65536., 32.],
        end: [131068., -65536., 32.],
    };
    edge.parameter_range = [2., 4.];
    let row = source
        .planar_edge_parameters
        .as_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p.edge_id == id)
        .unwrap();
    row.geometry = DirectBodyPCurveGeometry::Line {
        origin: [-4., 0.],
        direction: [2., 0.],
    };
    row.parameter_range = [2., 4.];
    source.to_brep().unwrap();
    let before = source.clone();
    let reference = DirectBodyElementRef {
        kind: DirectBodyElementKind::Edge,
        id: id.clone(),
    };
    let DirectBodyLineEditResult::Changed(change) = insert_spatial_line(
        &source,
        DirectBodySpatialLineRequest {
            points: [[131076., -65536., 32.], [131076., -65533., 32.]],
            endpoint_references: [Some(&reference), None],
            endpoint_parameters: [Some(DirectBodySpatialLineParameter::Edge(3.)), None],
            budget: Budget::default(),
        },
        &mut allocate,
    )
    .unwrap() else {
        panic!("真实T切分");
    };
    assert_eq!(source, before);
    assert_eq!(change.source.plane_supports, before.plane_supports);
    assert_eq!(
        &change.source.vertices[..before.vertices.len()],
        before.vertices
    );
    let pieces = change
        .evolution
        .modified
        .iter()
        .find(|m| m.source.id == id)
        .unwrap();
    assert_eq!(pieces.results.len(), 2);
    let mut ranges = alloc::vec::Vec::new();
    for child in &pieces.results {
        let edge = change
            .source
            .edges
            .iter()
            .find(|e| e.id == child.id)
            .unwrap();
        assert_eq!(edge.line(), before.edges[0].line());
        ranges.push(edge.parameter_range);
    }
    ranges.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(ranges, [[2., 3.], [3., 4.]]);
    assert_eq!(
        (change.source.vertices.len(), change.source.edges.len()),
        (4, 3)
    );
    change.source.to_brep().unwrap();
}
#[test]
fn face_native_uv_is_revalidated_and_wrong_kind_or_outside_parameter_never_publishes() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_line_spatial_circle_source.json"
    ))
    .unwrap();
    let decoded = source.to_brep().unwrap();
    let at = decoded
        .topology
        .faces
        .iter()
        .position(|f| matches!(f.surface, rcmg_topo::SurfaceGeometry::CurveExtrusion { .. }))
        .unwrap();
    let uv = [
        [core::f32::consts::FRAC_PI_2, 0.2],
        [core::f32::consts::FRAC_PI_2, 0.6],
    ];
    let points = uv.map(|p| {
        let f = crate::api::kernel::surface::evaluate_surface_differential(
            &decoded.topology.faces[at].surface,
            p,
            crate::api::kernel::surface::ExactSurfaceDifferentialOptions::default(),
        )
        .unwrap();
        [f.point.x, f.point.y, f.point.z]
    });
    let face = DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: source.faces[at].id.clone(),
    };
    let mut n = 0;
    let result = insert_spatial_line(
        &source,
        DirectBodySpatialLineRequest {
            points,
            endpoint_references: [Some(&face), Some(&face)],
            endpoint_parameters: uv.map(|uv| Some(DirectBodySpatialLineParameter::Face(uv))),
            budget: Budget::default(),
        },
        &mut || {
            n += 1;
            format!("witness_{n}")
        },
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("实际native Surface两点");
    };
    assert_eq!(change.source.faces, source.faces);
    assert_eq!(change.source.pcurves, source.pcurves);
    for wrong in [
        DirectBodySpatialLineParameter::Edge(0.2),
        DirectBodySpatialLineParameter::Face([uv[0][0], 2.]),
    ] {
        assert!(
            insert_spatial_line(
                &source,
                DirectBodySpatialLineRequest {
                    points,
                    endpoint_references: [Some(&face), Some(&face)],
                    endpoint_parameters: [Some(wrong), None],
                    budget: Budget::default()
                },
                &mut || panic!("假参数不分配")
            )
            .is_err()
        );
    }
}

#[test]
fn two_valid_surface_points_do_not_make_the_off_surface_chord_a_pcurve() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_line_spatial_circle_source.json"
    ))
    .unwrap();
    let frozen = serde_json::to_vec(&source).unwrap();
    let decoded = source.to_brep().unwrap();
    let at = decoded
        .topology
        .faces
        .iter()
        .position(|f| matches!(f.surface, rcmg_topo::SurfaceGeometry::CurveExtrusion { .. }))
        .unwrap();
    let uv = [
        [core::f32::consts::FRAC_PI_4, 0.2],
        [3. * core::f32::consts::FRAC_PI_4, 0.6],
    ];
    let points = uv.map(|p| {
        let f = crate::api::kernel::surface::evaluate_surface_differential(
            &decoded.topology.faces[at].surface,
            p,
            crate::api::kernel::surface::ExactSurfaceDifferentialOptions::default(),
        )
        .unwrap();
        [f.point.x, f.point.y, f.point.z]
    });
    let face = DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: source.faces[at].id.clone(),
    };
    let result = insert_spatial_line(
        &source,
        DirectBodySpatialLineRequest {
            points,
            endpoint_references: [Some(&face), Some(&face)],
            endpoint_parameters: uv.map(|uv| Some(DirectBodySpatialLineParameter::Face(uv))),
            budget: Budget::default(),
        },
        &mut || panic!("尚无完整影响证书的chord不得半提交或新增pcurve"),
    );
    assert!(matches!(result, Err(Error::UnsupportedIntersection)));
    assert_eq!(serde_json::to_vec(&source).unwrap(), frozen);
}
