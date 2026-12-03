//! 上下文只读资格与执行段资格分开；不以试画/ID分配探测支持。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, ExactTopologyEntity as Entity, OrientedEdge};

fn check(source: &DirectBodySource, face: &str) -> Result<(), DirectBodyLineError> {
    source.check_planar_face_line_context(face, DirectBodyLineBudget::default())
}

#[test]
fn valid_solid_open_shell_and_same_face_loose_edges_share_read_only_context() {
    let allocations = core::cell::Cell::new(0);
    let mut allocate = || {
        allocations.set(allocations.get() + 1);
        format!("context-{}", allocations.get())
    };
    let shell = unit_face(&mut allocate);
    let (solid, cap) = unit(&mut allocate);
    let edge = draw(&solid, &cap, [0.25, 0.25], [0.75, 0.25], &mut allocate);
    let count = allocations.get();
    for (source, face) in [
        (&shell, &shell.faces[0].id),
        (&solid, &cap),
        (&edge.source, &cap),
    ] {
        let frozen = source.clone();
        check(source, face).unwrap();
        assert_eq!(source, &frozen);
    }
    assert_eq!(allocations.get(), count, "纯查询不接受或调用持久ID分配器");
}

#[test]
fn face_reference_must_exist_and_have_face_kind_and_source_ids_must_be_valid() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    for invalid in ["missing-face", source.edges[0].id.as_str()] {
        assert!(matches!(
            check(&source, invalid),
            Err(DirectBodyLineError::Source(error))
                if matches!(*error, DirectBodySourceError::MissingReference(_))
        ));
    }
    let mut invalid = source.clone();
    invalid.vertices[1].id = invalid.vertices[0].id.clone();
    let frozen = invalid.clone();
    assert!(matches!(
        check(&invalid, &face),
        Err(DirectBodyLineError::Source(error))
            if matches!(*error, DirectBodySourceError::InvalidStableId(_))
    ));
    assert_eq!(invalid, frozen);
}

#[test]
fn unrelated_plane_edges_do_not_disable_the_target_context_or_enter_its_scope() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    let edge = draw(&source, &face, [0.25, 0.25], [0.75, 0.25], &mut allocate);
    let other = edge
        .source
        .faces
        .iter()
        .find(|item| item.id != face)
        .unwrap();
    let frozen = edge.source.clone();
    check(&edge.source, &other.id).unwrap();
    let other_scope = edge
        .source
        .planar_face_line_scope(&other.id, Default::default())
        .unwrap();
    assert!(
        edge.inserted_edges
            .iter()
            .all(|id| !other_scope.edges.iter().any(|edge| &edge.edge_id == id))
    );
    assert_eq!(edge.source, frozen);
    let mut topology = source.to_brep().unwrap().topology;
    add_line(
        &mut topology,
        XYZ::new(0.25, 0.25, 9.),
        XYZ::new(0.75, 0.25, 9.),
    );
    let mixed = encode_roots(&topology, source.tolerance, &mut allocate);
    let target = &mixed.faces[source.faces.iter().position(|f| f.id == face).unwrap()].id;
    let snapshot = mixed.clone();
    check(&mixed, target).unwrap();
    let scope = mixed
        .planar_face_line_scope(target, Default::default())
        .unwrap();
    assert!(
        !scope
            .edges
            .iter()
            .any(|edge| edge.edge_id == mixed.edges.last().unwrap().id)
    );
    assert_eq!(mixed, snapshot);
}

#[test]
fn unrelated_point_and_loop_roots_are_preserved_without_becoming_target_plane_facts() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    let at = source.faces.iter().position(|f| f.id == face).unwrap();
    for add_loop in [false, true] {
        let mut topology = source.to_brep().unwrap().topology;
        if add_loop {
            let a = XYZ::new(10., 0., 0.);
            let b = XYZ::new(11., 0., 0.);
            let c = XYZ::new(10., 1., 0.);
            let vertices = [
                topology.add_vertex(a),
                topology.add_vertex(b),
                topology.add_vertex(c),
            ];
            let mut edges = Vec::new();
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                let edge = topology.add_edge(
                    vertices[from],
                    vertices[to],
                    CurveGeometry::Line {
                        start: topology.vertices[vertices[from].0].point,
                        end: topology.vertices[vertices[to].0].point,
                    },
                    (0., 1.),
                );
                edges.push(OrientedEdge::forward(edge));
            }
            let loop_id = topology.add_loop(true);
            topology.loops[loop_id.0].edges = edges;
        } else {
            topology.add_vertex(XYZ::new(10., 11., 12.));
        }
        let mixed = encode_roots(&topology, source.tolerance, &mut allocate);
        let decoded = mixed.to_brep().unwrap();
        assert!(decoded.roots.iter().any(|root| if add_loop {
            matches!(root, Entity::Loop(_))
        } else {
            matches!(root, Entity::Vertex(_))
        }));
        let frozen = mixed.clone();
        check(&mixed, &mixed.faces[at].id).unwrap();
        let facts = mixed
            .planar_face_line_scope(&mixed.faces[at].id, Default::default())
            .unwrap();
        assert_eq!(facts.vertices.len(), 4);
        assert_eq!(facts.edges.len(), 4);
        // 真相关的独立Loop仍明确拒绝，不能靠无关根正控扩大未支持域。
        if add_loop {
            let mut related = mixed.to_brep().unwrap().topology;
            for v in related.vertices.iter_mut().skip(8) {
                v.point.z = 1.;
            }
            for e in related.edges.iter_mut().skip(12) {
                if let CurveGeometry::Line { start, end } = &mut e.curve {
                    start.z = 1.;
                    end.z = 1.;
                }
            }
            let same_plane = encode_roots(&related, mixed.tolerance, &mut allocate);
            assert!(matches!(
                check(&same_plane, &same_plane.faces[at].id),
                Err(DirectBodyLineError::UnsupportedSource)
            ));
        }
        assert_eq!(mixed, frozen);
    }
}

#[test]
fn context_read_budget_does_not_approve_insert_work_or_uncertified_junctions() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    let source = draw(&source, &face, [0.25, 0.5], [0.75, 0.5], &mut allocate).source;
    let read_only = DirectBodyLineBudget {
        max_plane_edges: 0,
        max_arrangement_half_edges: 0,
        ..Default::default()
    };
    source
        .check_planar_face_line_context(&face, read_only)
        .unwrap();
    assert!(matches!(
        source.check_planar_face_line_context(
            "missing-face",
            DirectBodyLineBudget {
                max_source_elements: 0,
                ..Default::default()
            }
        ),
        Err(DirectBodyLineError::Budget)
    ));
    assert!(matches!(
        insert_planar_face_line(
            &source,
            &face,
            [0.75, 0.5],
            [0.75, 0.75],
            read_only,
            &mut || panic!("新增预算拒绝不得分配ID")
        ),
        Err(DirectBodyLineError::Budget)
    ));
    let frozen = source.clone();
    // 精确 T 连接现已支持；上下文通过仍不能批准邻近但无法证明同点的连接。
    let joined = insert_planar_face_line(
        &source,
        &face,
        [0.5, 0.25],
        [0.5, 0.5],
        DirectBodyLineBudget::default(),
        &mut allocate,
    )
    .unwrap();
    assert!(matches!(joined, DirectBodyLineEditResult::Changed(_)));
    assert_eq!(source, frozen);
    assert!(matches!(
        insert_planar_face_line(
            &source,
            &face,
            [0.250001, 0.5],
            [0.5, 0.75],
            DirectBodyLineBudget::default(),
            &mut || panic!("无法证明的连接不得分配ID")
        ),
        Err(DirectBodyLineError::UncertifiedJunction)
    ));
    assert_eq!(source, frozen);
}

#[test]
fn legacy_query_does_not_upgrade_roots_or_mutate_saved_source() {
    let mut allocate = allocator();
    let (mut legacy, face) = unit(&mut allocate);
    legacy.version = LEGACY_DIRECT_BODY_SOURCE_VERSION;
    legacy.roots = None;
    let frozen = legacy.clone();
    #[cfg(feature = "std")]
    let bytes = serde_json::to_vec(&legacy).unwrap();
    for _ in 0..2 {
        check(&legacy, &face).unwrap();
    }
    assert_eq!(legacy, frozen);
    assert_eq!(legacy.version, LEGACY_DIRECT_BODY_SOURCE_VERSION);
    assert!(legacy.roots.is_none());
    #[cfg(feature = "std")]
    assert_eq!(serde_json::to_vec(&legacy).unwrap(), bytes);
}

fn add_line(topology: &mut BRepTopology, start: XYZ<f32>, end: XYZ<f32>) {
    let a = topology.add_vertex(start);
    let b = topology.add_vertex(end);
    topology.add_edge(a, b, CurveGeometry::Line { start, end }, (0., 1.));
}

fn encode_roots(
    topology: &BRepTopology,
    tolerance: f32,
    allocate: &mut impl FnMut() -> String,
) -> DirectBodySource {
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots(topology).unwrap();
    DirectBodySource::from_brep_with_roots(topology, tolerance, roots.roots(), allocate).unwrap()
}
