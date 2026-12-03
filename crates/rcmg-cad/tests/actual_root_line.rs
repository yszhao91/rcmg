//! LastEdgeR6空源/散边续画的公共作者、身份与闭圈回归。
#![cfg(feature = "std")]
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::{
    DirectBodyElementKind, DirectBodyLineBudget, DirectBodyLineChange, DirectBodyLineEditResult,
    DirectBodyLineError, DirectBodyPlane, DirectBodyRootLineRequest, DirectBodySource,
    insert_planar_root_line,
};

#[path = "actual_root_line/cases.rs"]
mod cases;
#[path = "actual_root_line/scope.rs"]
mod scope;

fn insert(
    source: &DirectBodySource,
    plane: DirectBodyPlane,
    start: [f32; 2],
    end: [f32; 2],
    budget: DirectBodyLineBudget,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, DirectBodyLineError> {
    insert_planar_root_line(
        source,
        DirectBodyRootLineRequest {
            plane,
            start,
            end,
            endpoint_vertices: [None; 2],
        },
        budget,
        allocator,
    )
}

fn xy() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}

fn empty() -> DirectBodySource {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "fixtures/direct_root_line_last_edge_empty.json"
    ))
    .unwrap();
    source.to_brep().unwrap();
    assert!(source.vertices.is_empty() && source.edges.is_empty() && source.faces.is_empty());
    source
}

fn loose() -> DirectBodySource {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "fixtures/direct_root_line_last_edge_input.json"
    ))
    .unwrap();
    source.to_brep().unwrap();
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (2, 1, 0)
    );
    source
}

fn draw(
    source: &DirectBodySource,
    a: [f32; 2],
    b: [f32; 2],
    serial: &mut u32,
) -> DirectBodyLineChange {
    let snapshot = source.clone();
    let mut allocate = || {
        *serial += 1;
        format!("actual_root_line_{serial}")
    };
    let result = insert(source, xy(), a, b, Default::default(), &mut allocate).unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("本笔应真实增加一条线")
    };
    assert_eq!(*source, snapshot);
    for old in &source.vertices {
        assert_eq!(
            change.source.vertices.iter().find(|next| next.id == old.id),
            Some(old)
        );
    }
    for old in &source.edges {
        assert_eq!(
            change.source.edges.iter().find(|next| next.id == old.id),
            Some(old)
        );
    }
    assert_eq!(change.inserted_edges.len(), 1);
    assert_eq!(
        change.source.version,
        rcmg_cad::api::modeling::direct::NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
    );
    assert!(
        change.source.plane_supports.is_some()
            && change.source.planar_vertex_parameters.is_some()
            && change.source.planar_edge_parameters.is_some()
    );
    assert_eq!(change.source.tolerance, source.tolerance);
    let bytes = serde_json::to_vec(&change.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reopened, change.source);
    reopened.to_brep().unwrap();
    *change
}

#[test]
fn actual_empty_source_first_line_does_not_create_a_fake_face() {
    let mut serial = 0;
    let change = draw(&empty(), [-1.25, 0.125], [2.75, 0.125], &mut serial);
    let source = &change.source;
    assert_eq!((source.vertices.len(), source.edges.len()), (2, 1));
    assert!(source.loops.is_empty() && source.faces.is_empty() && source.shells.is_empty());
    assert!(source.solids.is_empty() && source.pcurves.is_empty());
    assert!(change.primary_face.is_none());
    let roots = source.roots.as_ref().unwrap();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].kind, DirectBodyElementKind::Edge);
    assert_eq!(roots[0].id, change.inserted_edges[0]);
    let points = [[-1.25, 0.125, 0.], [2.75, 0.125, 0.]];
    for (id, point) in change.endpoint_vertices.iter().zip(points) {
        assert_eq!(
            source
                .vertices
                .iter()
                .find(|v| &v.id == id)
                .unwrap()
                .position,
            point
        );
    }
}

#[test]
fn actual_last_loose_edge_continues_at_the_old_vertex_and_reverse_is_noop() {
    let source = loose();
    let old_endpoint = source.edges[0].end_vertex.clone();
    let mut serial = 0;
    let change = draw(&source, [2., 1.], [0., 1.], &mut serial);
    assert_eq!(
        (change.source.vertices.len(), change.source.edges.len()),
        (3, 2)
    );
    assert_eq!(change.endpoint_vertices[0], old_endpoint);
    assert!(change.source.faces.is_empty() && change.primary_face.is_none());
    let prior = serial;
    let mut allocate = || {
        serial += 1;
        format!("must_not_allocate_{serial}")
    };
    let result = insert(
        &change.source,
        xy(),
        [0., 1.],
        [2., 1.],
        Default::default(),
        &mut allocate,
    )
    .unwrap();
    assert!(matches!(result, DirectBodyLineEditResult::NoOp));
    assert_eq!(serial, prior);
}

#[test]
fn empty_source_rectangle_closes_with_the_same_old_edges_and_real_pcurves() {
    let mut source = empty();
    let mut serial = 0;
    let points = [[0., 0.], [2., 0.], [2., 1.], [0., 1.], [0., 0.]];
    let mut first = None;
    let mut last = None;
    for (at, pair) in points.windows(2).enumerate() {
        let change = draw(&source, pair[0], pair[1], &mut serial);
        if at == 0 {
            first = Some(change.endpoint_vertices[0].clone());
        }
        if let Some(last) = last {
            assert_eq!(change.endpoint_vertices[0], last);
        }
        last = Some(change.endpoint_vertices[1].clone());
        if at < 3 {
            assert!(change.source.faces.is_empty() && change.primary_face.is_none());
        } else {
            assert_eq!(change.endpoint_vertices[1], first.clone().unwrap());
            assert_eq!(
                change.primary_face.as_deref(),
                Some(change.source.faces[0].id.as_str())
            );
        }
        source = change.source;
    }
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.loops.len(),
            source.faces.len(),
            source.shells.len()
        ),
        (4, 4, 1, 1, 1)
    );
    assert_eq!(source.pcurves.len(), 4);
    assert!(source.solids.is_empty());
    assert_eq!(source.roots.as_ref().unwrap().len(), 1);
    assert_eq!(
        source.roots.as_ref().unwrap()[0].kind,
        DirectBodyElementKind::Shell
    );
    let decoded = source.to_brep().unwrap();
    let id = decoded.index[&source.faces[0].id].index;
    let area = measure_face_area(
        &decoded.topology,
        rcmg_topo::FaceId(id),
        ExactFaceAreaOptions::default(),
    )
    .unwrap();
    assert_eq!(area, 2.);
    let uses = source
        .loops
        .iter()
        .flat_map(|ring| &ring.edges)
        .map(|edge| edge.edge_id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        uses,
        source.edges.iter().map(|edge| edge.id.as_str()).collect()
    );
}

#[test]
fn root_line_invalid_inputs_and_near_identity_reject_before_allocation() {
    for (source, plane, a, b, budget) in [
        (empty(), xy(), [f32::NAN, 0.], [1., 0.], Default::default()),
        (
            empty(),
            DirectBodyPlane {
                u_axis: [0.; 3],
                ..xy()
            },
            [0., 0.],
            [1., 0.],
            Default::default(),
        ),
        (
            empty(),
            xy(),
            [0., 0.],
            [1., 0.],
            DirectBodyLineBudget {
                max_plane_edges: 0,
                ..Default::default()
            },
        ),
        (
            loose(),
            xy(),
            [2., f32::from_bits(1f32.to_bits() + 1)],
            [0., 1.],
            Default::default(),
        ),
    ] {
        let snapshot = source.clone();
        let mut allocated = 0;
        let mut allocate = || {
            allocated += 1;
            format!("must_not_allocate_{allocated}")
        };
        assert!(insert(&source, plane, a, b, budget, &mut allocate).is_err());
        assert_eq!(allocated, 0);
        assert_eq!(source, snapshot);
    }
    let mut allocated = 0;
    let error = insert(
        &empty(),
        xy(),
        [0., 0.],
        [0., 0.],
        Default::default(),
        &mut || {
            allocated += 1;
            format!("bad_{allocated}")
        },
    )
    .unwrap_err();
    assert!(matches!(
        error,
        DirectBodyLineError::DegenerateOrUncertainLine
    ));
    assert_eq!(allocated, 0);
}
