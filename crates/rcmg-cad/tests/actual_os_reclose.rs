//! 正常App非dyadic实物03作者：同一残线/边界稳定Vertex，两个方向必须同样重闭。
#![cfg(feature = "std")]
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::{
    DirectBodyElementKind, DirectBodyLineBudget, DirectBodyLineEditResult, DirectBodySource,
    insert_planar_face_line,
};

const LEFT: &str = "body_84504fc8-4405-4d72-9126-917fd0205a50";
const MIDDLE: &str = "body_99902077-a87c-44d4-b820-cbde4928c6a7";
const REMAINING: &str = "body_b74cb953-f342-4edd-816d-7c7ae317cc55";

fn fixture() -> DirectBodySource {
    let source: DirectBodySource =
        serde_json::from_str(include_str!("fixtures/direct_line_actual_os03_erased.json")).unwrap();
    source.to_brep().unwrap();
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (7, 7, 1)
    );
    assert!(source.edges.iter().any(|edge| edge.id == REMAINING));
    source
}

fn uv(source: &DirectBodySource, id: &str) -> [f32; 2] {
    let vertex = source
        .vertices
        .iter()
        .find(|vertex| vertex.id == id)
        .unwrap();
    assert_eq!(vertex.position[2].to_bits(), 0);
    [vertex.position[0], vertex.position[1]]
}

fn reclose(start_id: &str, end_id: &str) {
    let source = fixture();
    let face = &source.faces[0].id;
    source
        .check_planar_face_line_context(face, Default::default())
        .unwrap();
    assert_eq!(
        uv(&source, LEFT).map(f32::to_bits),
        [3_221_225_472, 1_031_434_696]
    );
    assert_eq!(
        uv(&source, MIDDLE).map(f32::to_bits),
        [1_048_945_448, 1_029_941_760]
    );
    let snapshot = source.clone();
    let mut serial = 0;
    let mut allocate = || {
        serial += 1;
        format!("actual_os_reclose_{serial}")
    };
    let result = insert_planar_face_line(
        &source,
        face,
        uv(&source, start_id),
        uv(&source, end_id),
        DirectBodyLineBudget::default(),
        &mut allocate,
    );
    let change = match result
        .unwrap_or_else(|error| panic!("真实03源 {start_id} -> {end_id} 重闭失败：{error:?}"))
    {
        DirectBodyLineEditResult::Changed(change) => *change,
        DirectBodyLineEditResult::NoOp => panic!("缺段重闭必须真实改变作者"),
    };
    assert_eq!(source, snapshot, "公共作者入口不得改输入源");
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (7, 8, 2)
    );
    assert_eq!(
        change.endpoint_vertices,
        [start_id.to_owned(), end_id.to_owned()]
    );
    assert_eq!(change.inserted_edges.len(), 1);
    // 本次是已有面域的双域分区，没有唯一新内面；不能要求虚构 primary。
    assert!(change.primary_face.is_none());
    for vertex in &source.vertices {
        assert_eq!(
            change
                .source
                .vertices
                .iter()
                .find(|next| next.id == vertex.id),
            Some(vertex)
        );
    }
    for edge in &source.edges {
        assert_eq!(
            change.source.edges.iter().find(|next| next.id == edge.id),
            Some(edge)
        );
    }
    for id in [change.inserted_edges[0].as_str(), REMAINING] {
        assert_eq!(
            change
                .source
                .loops
                .iter()
                .flat_map(|ring| &ring.edges)
                .filter(|edge| edge.edge_id == id)
                .count(),
            2
        );
    }
    assert!(
        change
            .source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .all(|root| root.kind != DirectBodyElementKind::Edge)
    );
    change.source.to_brep().unwrap();
    // 独立Fraction(f32原输入)积分所得，不从被测分面/排列复制面积算法。
    // 下域精确值1197423775149605/281474976710656；上域=8-下域。
    let decoded = change.source.to_brep().unwrap();
    let mut areas = change
        .source
        .faces
        .iter()
        .map(|face| {
            measure_face_area(
                &decoded.topology,
                rcmg_topo::FaceId(decoded.index[&face.id].index),
                ExactFaceAreaOptions::default(),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    areas.sort_by(f64::total_cmp);
    assert!(
        (areas[0] - 3.745_896_174_705_063).abs() < 1e-6,
        "area={:?}",
        areas
    );
    assert!(
        (areas[1] - 4.254_103_825_294_937).abs() < 1e-6,
        "area={:?}",
        areas
    );
    let bytes = serde_json::to_vec(&change.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reopened, change.source);
    reopened.to_brep().unwrap();
}

#[test]
fn actual_os_reclose_inner_to_existing_boundary_vertex() {
    reclose(MIDDLE, LEFT);
}

#[test]
fn actual_os_reclose_existing_boundary_vertex_to_inner() {
    reclose(LEFT, MIDDLE);
}
