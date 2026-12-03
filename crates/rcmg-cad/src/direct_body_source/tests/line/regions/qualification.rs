//! 同Scope事实/显式预算/坏引用必须先于persistent allocator，不假称宿主权限或历史测试。
use super::*;
use core::cell::Cell;
#[test]
fn plane_scope_reports_true_raw_faces_edges_vertices_without_unrelated_plane_or_independent_point()
{
    let mut allocate = allocator();
    let source = mixed(&mut allocate);
    let before = source.clone();
    let target = source
        .faces
        .iter()
        .find(|f| f.plane().unwrap().origin[2] == 0.)
        .unwrap();
    let root = source
        .planar_root_line_scope(xy(), DirectBodyLineBudget::default())
        .unwrap();
    let face = source
        .planar_face_line_scope(&target.id, DirectBodyLineBudget::default())
        .unwrap();
    assert_eq!(root.faces, vec![target.id.clone()]);
    assert_eq!(face.faces, root.faces);
    assert_eq!(root.edges.len(), 4);
    assert_eq!(root.vertices.len(), 4);
    assert_eq!(face.edges, root.edges);
    assert_eq!(face.vertices, root.vertices);
    let point = source
        .vertices
        .iter()
        .find(|v| v.position == [20., 21., 22.])
        .unwrap();
    assert!(!root.vertices.iter().any(|v| v.vertex_id == point.id));
    for id in &root.vertices {
        let raw = source
            .vertices
            .iter()
            .find(|v| v.id == id.vertex_id)
            .unwrap();
        assert_eq!(
            raw.position.map(f32::to_bits),
            id.source_point.map(f32::to_bits)
        );
    }
    for id in &root.edges {
        let raw = source.edges.iter().find(|e| e.id == id.edge_id).unwrap();
        assert_eq!(
            raw.parameter_range,
            [id.parameter_range.0, id.parameter_range.1]
        );
        assert!(matches!(
            id.working_curve,
            rcmg_topo::ParametricCurve2D::Line { .. }
        ));
    }
    assert_eq!(source, before);
}
#[test]
fn exhausted_budget_stale_face_and_stale_endpoint_keep_source_and_allocator_unchanged() {
    let calls = Cell::new(0usize);
    let mut allocate = || {
        calls.set(calls.get() + 1);
        format!("qualify-{}", calls.get())
    };
    let e = empty(&mut allocate);
    let source = ring(
        e,
        [[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
        &mut allocate,
    );
    let before = source.clone();
    let allocated = calls.get();
    let request = || DirectBodyRootLineRequest {
        plane: xy(),
        start: [-3., 0.],
        end: [3., 0.],
        endpoint_vertices: [None, None],
    };
    let budget = DirectBodyLineBudget {
        max_plane_edges: 4,
        ..Default::default()
    };
    assert!(matches!(
        insert_planar_root_line(&source, request(), budget, &mut allocate),
        Err(DirectBodyLineError::Budget)
    ));
    assert!(
        insert_planar_face_line(
            &source,
            "retired-or-other-face",
            [-3., 0.],
            [3., 0.],
            DirectBodyLineBudget::default(),
            &mut allocate
        )
        .is_err()
    );
    let mut stale = request();
    stale.endpoint_vertices[0] = Some("retired-or-other-vertex");
    assert!(
        insert_planar_root_line(
            &source,
            stale,
            DirectBodyLineBudget::default(),
            &mut allocate
        )
        .is_err()
    );
    assert_eq!(source, before);
    assert_eq!(calls.get(), allocated);
}

#[path = "qualification/limits.rs"]
mod limits;
