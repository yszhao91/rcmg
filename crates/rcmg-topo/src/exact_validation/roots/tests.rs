use super::*;
use crate::{CurveGeometry, EdgeId, FaceId, OrientedEdge, ShellId, SurfaceGeometry, VertexId};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

fn path() -> BRepTopology {
    let mut body = BRepTopology::new();
    let vertices = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ]
    .map(|p| body.add_vertex(p));
    for at in 0..2 {
        body.add_edge(
            vertices[at],
            vertices[at + 1],
            CurveGeometry::Line {
                start: body.vertices[at].point,
                end: body.vertices[at + 1].point,
            },
            (0.0, 1.0),
        );
    }
    body
}

#[test]
fn shared_vertex_is_not_confused_with_redundant_root() {
    let body = path();
    let roots = [Entity::Edge(EdgeId(0)), Entity::Edge(EdgeId(1))];
    let result = validate_exact_brep_roots(&body, &roots).unwrap();
    assert_eq!(result.roots(), &roots);
    assert_eq!(
        result.stats(),
        ExactBRepRootStats {
            nodes: 5,
            incidences: 4
        }
    );
    assert!(!result.is_root(Entity::Vertex(VertexId(1))));
    let mut bad = roots.to_vec();
    bad.push(Entity::Vertex(VertexId(1)));
    assert!(matches!(
        validate_exact_brep_roots(&body, &bad),
        Err(ExactBRepRootError::RedundantRoot(_))
    ));
}

#[test]
fn missing_duplicate_kind_and_invalid_incidence_are_rejected() {
    let mut body = path();
    assert!(matches!(
        validate_exact_brep_roots(&body, &[]),
        Err(ExactBRepRootError::MissingRoot(_))
    ));
    let edge = Entity::Edge(EdgeId(0));
    assert!(matches!(
        validate_exact_brep_roots(&body, &[edge, edge]),
        Err(ExactBRepRootError::DuplicateRoot(_))
    ));
    assert!(matches!(
        validate_exact_brep_roots(&body, &[Entity::Model]),
        Err(ExactBRepRootError::InvalidRootKind(_))
    ));
    body.edges[0].end_vertex = VertexId(99);
    assert!(matches!(
        infer_exact_brep_roots(&body),
        Err(ExactBRepRootError::MissingElement(_))
    ));
}

#[test]
fn closed_shell_requires_solid_owner_instead_of_a_root_escape() {
    let mut body = BRepTopology::new();
    let shell = body.add_shell(true);
    assert!(matches!(
        infer_exact_brep_roots(&body),
        Err(ExactBRepRootError::ClosedShellWithoutSolid(_))
    ));
    body.add_solid(shell);
    // 本测试仅证明所有权；空壳/几何仍须被原strict validator拒绝。
    let result = infer_exact_brep_roots(&body).unwrap();
    assert_eq!(result.roots(), &[Entity::Solid(0)]);
    assert!(matches!(
        validate_exact_brep_roots(&body, &[Entity::Solid(0), Entity::Shell(shell)]),
        Err(ExactBRepRootError::RedundantRoot(_))
    ));
}

#[test]
fn shared_edge_between_distinct_faces_has_single_authority_and_linear_visits() {
    let mut body = path();
    for _ in 0..2 {
        let ring = body.add_loop(true);
        body.loops[ring.0]
            .edges
            .push(OrientedEdge::forward(EdgeId(0)));
        body.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            )),
            ring,
        );
    }
    let roots = [
        Entity::Face(FaceId(0)),
        Entity::Face(FaceId(1)),
        Entity::Edge(EdgeId(1)),
    ];
    let result = validate_exact_brep_roots(&body, &roots).unwrap();
    assert_eq!(
        result.stats(),
        ExactBRepRootStats {
            nodes: 9,
            incidences: 8
        }
    );
    // 共享同一face给两个shell在本所有权投影中不重访，但原strict validator仍拒多owner。
    for _ in 0..2 {
        let shell = body.add_shell(false);
        body.shells[shell.0].faces.push(FaceId(0));
    }
    let roots = [
        Entity::Shell(ShellId(0)),
        Entity::Shell(ShellId(1)),
        Entity::Face(FaceId(1)),
        Entity::Edge(EdgeId(1)),
    ];
    assert!(validate_exact_brep_roots(&body, &roots).is_ok());
    let bad = [
        Entity::Shell(ShellId(0)),
        Entity::Shell(ShellId(1)),
        Entity::Face(FaceId(0)),
    ];
    assert!(matches!(
        validate_exact_brep_roots(&body, &bad),
        Err(ExactBRepRootError::RedundantRoot(_))
    ));
}

#[test]
fn isolated_vertices_and_empty_graph_have_defined_roots_without_dfs() {
    let mut body = BRepTopology::new();
    assert!(infer_exact_brep_roots(&body).unwrap().roots().is_empty());
    for at in 0..1000 {
        body.add_vertex(XYZ::new(at as f32, 0.0, 0.0));
    }
    let result = infer_exact_brep_roots(&body).unwrap();
    assert_eq!(result.roots().len(), 1000);
    assert_eq!(
        result.stats(),
        ExactBRepRootStats {
            nodes: 1000,
            incidences: 0
        }
    );
}
