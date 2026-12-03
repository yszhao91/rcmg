//! 真实Plane Face作者声明、原删边器和统一预算；不构造第二份几何或放宽Codec。
use super::*;
use crate::direct_body_source::{
    DirectBodyLineBudget, DirectBodyLineError, PlanarFaceRequest, create_planar_face,
    direct_body_erase_source_element_count, erase_body_edges,
};
use alloc::{format, string::String, vec};

fn fixture() -> DirectBodySource {
    let plane = DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    };
    let mut serial = 0;
    let mut source = create_planar_face(
        PlanarFaceRequest {
            plane,
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut || {
            serial += 1;
            format!("native_lifecycle_{serial}")
        },
    )
    .unwrap();
    source.version = NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION;
    source.analytic_curves = Some(vec![]);
    let plane_id = String::from("native_lifecycle_plane");
    source.plane_supports = Some(vec![DirectBodyPlaneSupport {
        id: plane_id.clone(),
        plane,
    }]);
    // 按同一原Edge/端点参数读取原Face pcurve；不假设稠密Vertex顺序等于输入角点顺序。
    source.planar_vertex_parameters = Some(
        source
            .vertices
            .iter()
            .map(|v| DirectBodyPlanarVertexParameter {
                vertex_id: v.id.clone(),
                plane_id: plane_id.clone(),
                uv: original_uv(&source, &v.id),
            })
            .collect(),
    );
    source.planar_edge_parameters = Some(
        source
            .edges
            .iter()
            .map(|edge| {
                let pcurve = source
                    .pcurves
                    .iter()
                    .find(|p| p.edge_id == edge.id)
                    .unwrap();
                DirectBodyPlanarEdgeParameter {
                    edge_id: edge.id.clone(),
                    plane_id: plane_id.clone(),
                    geometry: pcurve.geometry.clone(),
                    parameter_range: edge.parameter_range,
                }
            })
            .collect(),
    );
    source.to_brep().unwrap();
    source
}

fn original_uv(source: &DirectBodySource, vertex: &str) -> [f32; 2] {
    let edge = source
        .edges
        .iter()
        .find(|e| e.start_vertex == vertex || e.end_vertex == vertex)
        .unwrap();
    let row = source
        .pcurves
        .iter()
        .find(|p| p.edge_id == edge.id)
        .unwrap();
    let DirectBodyPCurveGeometry::Line { origin, direction } = &row.geometry else {
        panic!()
    };
    let parameter = edge.parameter_range[usize::from(edge.end_vertex == vertex)];
    rcmg_topo::ParametricCurve2D::Line {
        origin: *origin,
        direction: *direction,
    }
    .evaluate(parameter)
    .unwrap()
}

#[test]
fn native_count_is_shared_by_line_and_erase_and_precedes_any_identity_allocation() {
    let source = fixture();
    let snapshot = source.clone();
    let decoded = source.to_brep().unwrap();
    let native = crate::direct_body_source::native_parameter_entry_count(&source).unwrap();
    assert_eq!(native, 9);
    let total = rcmg_topo::exact_brep_entry_count(&decoded.topology).unwrap()
        + decoded.roots.len()
        + native;
    assert_eq!(total, 51);
    assert_eq!(
        direct_body_erase_source_element_count(&source).unwrap(),
        total
    );
    let error = source
        .planar_face_line_scope(
            &source.faces[0].id,
            DirectBodyLineBudget {
                max_source_elements: total - 1,
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(matches!(error, DirectBodyLineError::Budget), "{error:?}");
    let result = erase_body_edges(
        &source,
        &[source.edges[0].id.as_str()],
        crate::direct_body_source::DirectBodyEraseBudget {
            max_source_elements: total - 1,
            ..Default::default()
        },
        &mut || panic!("native关联已计入原预检，失败不能分配身份"),
    );
    assert!(matches!(
        result,
        Err(crate::direct_body_source::DirectBodyEraseError::Budget)
    ));
    assert_eq!(source, snapshot);
}

#[test]
fn deleting_face_boundary_keeps_native_wire_then_last_edges_leave_legal_v4_empty_source() {
    let source = fixture();
    let selected = &source.edges[0].id;
    let result = erase_body_edges(
        &source,
        &[selected.as_str()],
        Default::default(),
        &mut || panic!("单面边界退面没有新几何身份"),
    )
    .unwrap();
    let wire = result.source;
    assert_eq!(wire.version, NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION);
    assert!(wire.faces.is_empty());
    assert_eq!(wire.edges.len(), 3);
    assert_eq!(wire.planar_edge_parameters.as_ref().unwrap().len(), 3);
    assert_eq!(
        wire.planar_vertex_parameters.as_ref().unwrap(),
        source.planar_vertex_parameters.as_ref().unwrap()
    );
    for old in source
        .planar_edge_parameters
        .as_ref()
        .unwrap()
        .iter()
        .filter(|e| e.edge_id != *selected)
    {
        assert!(wire.planar_edge_parameters.as_ref().unwrap().contains(old));
    }
    wire.to_brep().unwrap();
    let remaining = wire.edges.iter().map(|e| e.id.as_str()).collect::<Vec<_>>();
    let empty = erase_body_edges(&wire, &remaining, Default::default(), &mut || {
        panic!("最后散边删除不分配身份")
    })
    .unwrap()
    .source;
    assert_eq!(empty.version, NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION);
    assert!(empty.vertices.is_empty() && empty.edges.is_empty() && empty.faces.is_empty());
    assert_eq!(empty.plane_supports, Some(vec![]));
    assert_eq!(empty.planar_vertex_parameters, Some(vec![]));
    assert_eq!(empty.planar_edge_parameters, Some(vec![]));
    assert_eq!(empty.analytic_curves, Some(vec![]));
    assert_eq!(empty.roots, Some(vec![]));
    empty.to_brep().unwrap();
    source.to_brep().unwrap();
}

#[test]
fn same_stable_native_rows_merge_once_but_conflicting_uv_is_never_coordinate_welded() {
    let source = fixture();
    let mut target = source.clone();
    merge(
        &mut target,
        source.plane_supports.clone(),
        source.planar_vertex_parameters.clone(),
        source.planar_edge_parameters.clone(),
    )
    .unwrap();
    assert_eq!(target, source);
    let mut bad = source.planar_vertex_parameters.clone().unwrap();
    bad[0].uv[0] = 0.25;
    assert!(matches!(
        merge(
            &mut target,
            source.plane_supports.clone(),
            Some(bad),
            source.planar_edge_parameters.clone()
        ),
        Err(Error::InvalidNativeParameter(_))
    ));
    assert_eq!(target, source);
}
