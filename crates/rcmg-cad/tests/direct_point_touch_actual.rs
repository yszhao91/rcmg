//! 普通App r5原件及公共Provider同值请求的数学回归；不是GPU或鼠标已通过证明。
#![cfg(feature = "std")]
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::*;
use rcmg_topo::VertexId;
fn area(source: &DirectBodySource) -> f64 {
    let d = source.to_brep().unwrap();
    d.topology
        .faces
        .iter()
        .map(|f| measure_face_area(&d.topology, f.id, ExactFaceAreaOptions::default()).unwrap())
        .sum()
}
fn neighbors(source: &DirectBodySource, id: &str) -> Vec<String> {
    source
        .edges
        .iter()
        .filter_map(|e| {
            if e.start_vertex == id {
                Some(e.end_vertex.clone())
            } else if e.end_vertex == id {
                Some(e.start_vertex.clone())
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn actual_r5_nested_bowtie_closes_in_both_directions_without_retiring_crossing_identity_or_area() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "fixtures/direct_point_touch_actual_r5_source.json"
    ))
    .unwrap();
    let request: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/direct_point_touch_actual_r5_request.json"
    ))
    .unwrap();
    let a = &request["arguments"];
    let plane: DirectBodyPlane = serde_json::from_value(a["plane"].clone()).unwrap();
    let mut uv: [[f32; 2]; 2] = [
        serde_json::from_value::<[f32; 2]>(a["start"].clone()).unwrap(),
        serde_json::from_value::<[f32; 2]>(a["end"].clone()).unwrap(),
    ];
    let mut ids = [
        a["endpoint_vertices"][0].as_str().unwrap(),
        a["endpoint_vertices"][1].as_str().unwrap(),
    ];
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.loops.len(),
            source.faces.len()
        ),
        (17, 17, 7, 4)
    );
    let decoded = source.to_brep().unwrap();
    let handle = decoded.native_parameters.plane_index(plane).unwrap();
    for side in 0..2 {
        let location = decoded.index.get(ids[side]).unwrap();
        assert_eq!(location.kind, DirectBodyElementKind::Vertex);
        assert_eq!(
            decoded
                .native_parameters
                .vertex_uv(handle, VertexId(location.index)),
            Some(uv[side])
        );
    }
    let d_neighbor = neighbors(&source, ids[0]);
    let a_neighbor = neighbors(&source, ids[1]);
    assert_eq!(d_neighbor.len(), 1);
    assert_eq!(a_neighbor, d_neighbor);
    let crossing = &d_neighbor[0];
    let crossing_neighbors = neighbors(&source, crossing);
    assert_eq!(crossing_neighbors.len(), 4);
    let original = serde_json::to_vec(&source).unwrap();
    let limit = 20. * f64::from(source.tolerance);
    assert!((area(&source) - 8.).abs() <= limit, "独立原始外域面积8");
    for reverse in [false, true] {
        if reverse {
            uv.reverse();
            ids.reverse();
        }
        let mut calls = 0;
        let result = insert_planar_root_line(
            &source,
            DirectBodyRootLineRequest {
                plane,
                start: uv[0],
                end: uv[1],
                endpoint_vertices: ids.map(Some),
            },
            Default::default(),
            &mut || {
                calls += 1;
                format!("actual_point_touch_{reverse}_{calls}")
            },
        )
        .unwrap();
        let DirectBodyLineEditResult::Changed(change) = result else {
            panic!("实际缺失底边不能NoOp")
        };
        assert_eq!(change.endpoint_vertices, ids.map(str::to_string));
        assert_eq!(change.inserted_edges.len(), 1);
        assert_eq!(
            (
                change.source.vertices.len(),
                change.source.edges.len(),
                change.source.faces.len()
            ),
            (17, 18, 5)
        );
        for old in &source.vertices {
            assert_eq!(
                change.source.vertices.iter().find(|v| v.id == old.id),
                Some(old)
            );
        }
        for old in &source.edges {
            assert_eq!(
                change.source.edges.iter().find(|e| e.id == old.id),
                Some(old)
            );
        }
        assert_eq!(neighbors(&change.source, crossing), crossing_neighbors);
        // 原r5稳定A/D/X的独立二进制有理数面积，不用总面积抵消或本核反推期望。
        let checked = change.source.to_brep().unwrap();
        let mut wanted =
            [ids[0], ids[1], crossing.as_str()].map(|id| checked.index.get(id).unwrap().index);
        wanted.sort_unstable();
        let lower = checked
            .topology
            .faces
            .iter()
            .filter(|face| {
                let ring = &checked.topology.loops[face.outer_loop.0];
                let mut actual = ring
                    .edges
                    .iter()
                    .flat_map(|u| {
                        let e = &checked.topology.edges[u.edge_id.0];
                        [e.start_vertex.0, e.end_vertex.0]
                    })
                    .collect::<Vec<_>>();
                actual.sort_unstable();
                actual.dedup();
                ring.edges.len() == 3 && actual.as_slice() == wanted.as_slice()
            })
            .collect::<Vec<_>>();
        assert_eq!(lower.len(), 1, "真实A/D/X外三角须唯一");
        assert!(lower[0].inner_loops.is_empty(), "下三角不能带孔");
        let options = ExactFaceAreaOptions::default();
        let lower_area = measure_face_area(&checked.topology, lower[0].id, options).unwrap();
        let expected_lower = 549_756_338_175_f64 / 17_592_186_044_416_f64;
        assert!(
            (lower_area - expected_lower).abs() <= 1.0e-10,
            "reverse={reverse} lower={lower_area} expected={expected_lower}"
        );
        let edge = change
            .source
            .edges
            .iter()
            .find(|e| e.id == change.inserted_edges[0])
            .unwrap();
        assert_eq!([edge.start_vertex.as_str(), edge.end_vertex.as_str()], ids);
        assert!(
            (area(&change.source) - 8.).abs() <= limit,
            "闭圈只划分原材料，不能填/删孔"
        );
        let encoded = serde_json::to_vec(&change.source).unwrap();
        let read: DirectBodySource = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(read, change.source);
        read.to_brep().unwrap();
        assert_eq!(serde_json::to_vec(&source).unwrap(), original);
    }
    let mut calls = 0;
    let result = insert_planar_root_line(
        &source,
        DirectBodyRootLineRequest {
            plane,
            start: uv[0],
            end: uv[1],
            endpoint_vertices: ids.map(Some),
        },
        DirectBodyLineBudget {
            max_source_elements: 1,
            ..Default::default()
        },
        &mut || {
            calls += 1;
            format!("must_not_allocate_{calls}")
        },
    );
    assert!(matches!(result, Err(DirectBodyLineError::Budget)));
    assert_eq!(calls, 0);
    assert_eq!(serde_json::to_vec(&source).unwrap(), original);
}
