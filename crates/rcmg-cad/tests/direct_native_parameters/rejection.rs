//! 坏声明不得成为隐式Plane归属；负控只走公开Source Codec/serde。
use super::*;
fn rejected(source: &DirectBodySource) {
    let original = serde_json::to_value(source).unwrap();
    assert!(source.to_brep().is_err());
    assert_eq!(serde_json::to_value(source).unwrap(), original);
}

#[test]
fn missing_tables_legacy_native_fields_and_orphan_supports_are_rejected() {
    let mut s = empty(4);
    s.planar_edge_parameters = None;
    rejected(&s);
    let mut s = empty(2);
    s.plane_supports = Some(Vec::new());
    rejected(&s);
    let mut s = empty(4);
    s.plane_supports = Some(vec![DirectBodyPlaneSupport {
        id: "orphan".into(),
        plane: plane(),
    }]);
    rejected(&s);
    let mut s = native_line([0., 1.]);
    s.planar_vertex_parameters.as_mut().unwrap().pop();
    rejected(&s);
}

#[test]
fn stable_kind_wrong_trim_bad_frame_and_false_uv_do_not_grant_native_facts() {
    let original = native_line([0., 1.]);
    let mut s = original.clone();
    s.plane_supports.as_mut().unwrap()[0].id = s.vertices[0].id.clone();
    rejected(&s);
    let mut s = original.clone();
    s.planar_edge_parameters.as_mut().unwrap()[0].edge_id = s.vertices[0].id.clone();
    rejected(&s);
    let mut s = original.clone();
    s.planar_edge_parameters.as_mut().unwrap()[0].parameter_range = [1., 0.];
    rejected(&s);
    let mut s = original.clone();
    s.planar_vertex_parameters.as_mut().unwrap()[0].uv[0] += 1.;
    rejected(&s);
    let mut s = original.clone();
    s.plane_supports.as_mut().unwrap()[0].plane.u_axis = [0.; 3];
    rejected(&s);
    let mut s = original;
    s.planar_edge_parameters.as_mut().unwrap()[0].geometry = DirectBodyPCurveGeometry::Line {
        origin: [0.3, 0.7],
        direction: [0.5, 1.25],
    };
    rejected(&s);
}

#[test]
fn same_frame_aliases_duplicate_rows_and_native_wire_unknown_fields_are_rejected() {
    let original = native_line([0., 1.]);
    let mut s = original.clone();
    s.plane_supports
        .as_mut()
        .unwrap()
        .push(DirectBodyPlaneSupport {
            id: "alias".into(),
            plane: plane(),
        });
    rejected(&s);
    let mut s = original.clone();
    let duplicate = s.planar_vertex_parameters.as_ref().unwrap()[0].clone();
    s.planar_vertex_parameters.as_mut().unwrap().push(duplicate);
    rejected(&s);
    let mut raw = serde_json::to_value(original).unwrap();
    raw["planar_edge_parameters"][0]["face_id"] = serde_json::json!("invented");
    assert!(serde_json::from_value::<DirectBodySource>(raw).is_err());
}

#[test]
fn combined_native_rows_and_plane_budget_are_preflighted_before_index_construction() {
    let mut s = native_line([0., 1.]);
    let row = s.planar_vertex_parameters.as_ref().unwrap()[0].clone();
    s.planar_vertex_parameters = Some(vec![row; MAX_NATIVE_PARAMETER_ENTRIES]);
    assert_eq!(
        native_parameter_entry_count(&s).unwrap(),
        MAX_NATIVE_PARAMETER_ENTRIES + 2
    );
    assert!(matches!(
        s.to_brep(),
        Err(DirectBodySourceError::InvalidNativeParameter(
            "native关联表超过来源预算"
        ))
    ));
    let mut s = empty(4);
    s.plane_supports = Some(
        (0..=MAX_NATIVE_PLANE_SUPPORTS)
            .map(|n| DirectBodyPlaneSupport {
                id: format!("plane-{n}"),
                plane: plane(),
            })
            .collect(),
    );
    assert!(matches!(
        s.to_brep(),
        Err(DirectBodySourceError::InvalidNativeParameter(
            "native关联表超过来源预算"
        ))
    ));
}

#[test]
fn native_rows_do_not_expand_the_original_source_topology_trim_domain() {
    let mut s = native_line([0., 1.]);
    s.edges[0].parameter_range = [1., 0.];
    s.planar_edge_parameters.as_mut().unwrap()[0].parameter_range = [1., 0.];
    assert!(matches!(
        s.to_brep(),
        Err(DirectBodySourceError::TopologyValidation(_))
    ));
}
