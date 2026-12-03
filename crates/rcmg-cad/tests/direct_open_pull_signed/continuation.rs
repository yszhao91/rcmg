//! 新负向cap必须经过Source Reader后仍可用原Face Line，不只验一次拓扑输出。
use super::fixture::{allocate, partitioned};
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::*;

fn reopen(source: &DirectBodySource) -> DirectBodySource {
    let bytes = serde_json::to_vec(source).unwrap();
    let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&read, source);
    read.to_brep().unwrap();
    read
}

fn area(source: &DirectBodySource) -> f64 {
    let body = source.to_brep().unwrap();
    body.topology
        .faces
        .iter()
        .map(|face| {
            measure_face_area(&body.topology, face.id, ExactFaceAreaOptions::default()).unwrap()
        })
        .sum()
}

#[test]
fn recessed_native_cap_reopens_draws_with_certified_uv_and_duplicate_stays_noop() {
    let (original, selected, _) = partitioned();
    let pulled =
        pull_open_shell_face(&original, &selected, -0.25, &mut allocate("lowered")).unwrap();
    let source = reopen(&pulled.source);
    assert_eq!(source.version, NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION);
    assert!(!source.faces.iter().any(|face| face.id == selected));
    let scope = source
        .planar_face_line_scope(&pulled.primary_face, Default::default())
        .unwrap();
    assert_eq!(scope.faces, vec![pulled.primary_face.clone()]);
    assert_eq!(scope.vertices.len(), 4);
    assert_eq!(scope.edges.len(), 4);
    assert_eq!(scope.plane.origin[2], -0.25);
    let low: [f32; 2] = core::array::from_fn(|axis| {
        scope
            .vertices
            .iter()
            .map(|vertex| vertex.source_uv[axis])
            .fold(f32::INFINITY, f32::min)
    });
    let high: [f32; 2] = core::array::from_fn(|axis| {
        scope
            .vertices
            .iter()
            .map(|vertex| vertex.source_uv[axis])
            .fold(f32::NEG_INFINITY, f32::max)
    });
    let midpoint = (low[1] + high[1]) * 0.5;
    let a = [low[0] + (high[0] - low[0]) * 0.25, midpoint];
    let b = [low[0] + (high[0] - low[0]) * 0.75, midpoint];
    let before = source.clone();
    let result = insert_planar_face_line(
        &source,
        &pulled.primary_face,
        a,
        b,
        Default::default(),
        &mut allocate("cap_line"),
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("新cap内部真实Line必须提交")
    };
    assert_eq!(source, before);
    let next = reopen(&change.source);
    assert_eq!(
        (next.vertices.len(), next.edges.len(), next.faces.len()),
        (12, 16, 6)
    );
    assert_eq!(next.faces, source.faces);
    assert_eq!(next.shells, source.shells);
    assert_eq!(next.solids, source.solids);
    assert_eq!(next.pcurves.len(), source.pcurves.len());
    for row in &source.pcurves {
        assert!(
            next.pcurves.contains(row),
            "未改Face的原pcurve关联/曲线/trim逐值保留"
        );
    }
    assert!(next.solids.is_empty());
    for vertex in &source.vertices {
        assert_eq!(
            next.vertices.iter().find(|row| row.id == vertex.id),
            Some(vertex)
        );
    }
    for edge in &source.edges {
        assert_eq!(next.edges.iter().find(|row| row.id == edge.id), Some(edge));
    }
    for support in source.plane_supports.iter().flatten() {
        assert!(next.plane_supports.as_ref().unwrap().contains(support));
    }
    for row in source.planar_vertex_parameters.iter().flatten() {
        assert!(
            next.planar_vertex_parameters
                .as_ref()
                .unwrap()
                .contains(row)
        );
    }
    for row in source.planar_edge_parameters.iter().flatten() {
        assert!(next.planar_edge_parameters.as_ref().unwrap().contains(row));
    }
    let facts = next
        .planar_face_line_scope(&pulled.primary_face, Default::default())
        .unwrap();
    for (id, uv) in change.endpoint_vertices.iter().zip([a, b]) {
        let vertex = facts
            .vertices
            .iter()
            .find(|row| &row.vertex_id == id)
            .unwrap();
        assert_eq!(vertex.source_uv, uv, "必须原nativeUV，不回投影Gram再猜点");
        assert_eq!(vertex.source_point[2], -0.25);
        assert_eq!(
            next.vertices
                .iter()
                .find(|row| &row.id == id)
                .unwrap()
                .position,
            vertex.source_point
        );
    }
    assert!((area(&source) - 3.).abs() < 1e-6);
    assert!((area(&next) - 3.).abs() < 1e-6);
    let mut calls = 0;
    let duplicate = insert_planar_face_line(
        &next,
        &pulled.primary_face,
        b,
        a,
        Default::default(),
        &mut || {
            calls += 1;
            format!("forbidden_{calls}")
        },
    )
    .unwrap();
    assert!(matches!(duplicate, DirectBodyLineEditResult::NoOp));
    assert_eq!(calls, 0);
    // 旧cap引用已真正退役；同一源上不能用陈旧Face把新线落到旧平面。
    assert!(
        insert_planar_face_line(&next, &selected, a, b, Default::default(), &mut || {
            calls += 1;
            format!("forbidden_{calls}")
        })
        .is_err()
    );
    assert_eq!(calls, 0);
    assert_eq!(next, change.source);
    assert_eq!(source, pulled.source);
}
