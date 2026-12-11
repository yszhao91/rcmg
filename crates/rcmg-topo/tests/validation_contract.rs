//! 原公开验证器反例；只使用原拓扑ID，不按空间位置焊接或创建另一模型。
use rcmg_topo::{BRep, Shell, TopologyValidator, ValidationError};
fn vertex(m: &mut BRep, xyz: [f32; 3]) -> usize {
    let id = m.add_vertex(Default::default());
    let p = &mut m.vertices[id].position;
    p.x = xyz[0];
    p.y = xyz[1];
    p.z = xyz[2];
    id
}
fn face(m: &mut BRep, ids: &[usize]) -> usize {
    let edges = (0..ids.len())
        .map(|i| m.add_edge(ids[i], ids[(i + 1) % ids.len()]))
        .collect();
    m.add_face(edges)
}
#[test]
fn pinched_vertex_is_not_a_manifold_disk() {
    let mut m = BRep::new();
    for p in [
        [0., 0., 0.],
        [1., 0., 0.],
        [0., 1., 0.],
        [-1., 0., 0.],
        [0., -1., 0.],
    ] {
        vertex(&mut m, p);
    }
    let a = face(&mut m, &[0, 1, 2]);
    let b = face(&mut m, &[0, 3, 4]);
    let result = TopologyValidator::new(&m).is_manifold(&Shell::new(vec![a, b]));
    assert_eq!(result, Err(ValidationError::NonManifoldVertex(0)));
}
#[test]
fn shared_edge_same_direction_is_not_consistent_orientation() {
    let mut m = BRep::new();
    for p in [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
        vertex(&mut m, p);
    }
    let shared = m.add_edge(0, 1);
    let a = m.add_edge(1, 2);
    let b = m.add_edge(2, 0);
    let c = m.add_edge(1, 3);
    let d = m.add_edge(3, 0);
    let a = m.add_face(vec![shared, a, b]);
    let b = m.add_face(vec![shared, c, d]);
    let result = TopologyValidator::new(&m).check_orientation(&Shell::new(vec![a, b]));
    assert_eq!(
        result,
        Err(ValidationError::InconsistentOrientation(shared))
    );
}
#[test]
fn missing_edge_is_not_a_valid_manifold_reference() {
    let mut m = BRep::new();
    for p in [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]] {
        vertex(&mut m, p);
    }
    let a = face(&mut m, &[0, 1, 2]);
    m.faces[a].outer_loop[2] = usize::MAX;
    assert_eq!(
        TopologyValidator::new(&m).is_manifold(&Shell::new(vec![a])),
        Err(ValidationError::InvalidReference)
    );
}

fn adjacent_pair(reverse_second: bool) -> (BRep, Shell) {
    let mut m = BRep::new();
    for p in [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
        vertex(&mut m, p);
    }
    let e = m.add_edge(0, 1);
    let a = m.add_edge(1, 2);
    let b = m.add_edge(2, 0);
    let c = m.add_edge(1, 3);
    let d = m.add_edge(3, 0);
    let a = m.add_face(vec![e, a, b]);
    let mut ring = vec![e, c, d];
    if reverse_second {
        ring.reverse();
    }
    let b = m.add_face(ring);
    (m, Shell::new(vec![a, b]))
}

#[test]
fn edge_manifold_and_provided_orientation_are_distinct() {
    let (m, s) = adjacent_pair(false);
    let validator = TopologyValidator::new(&m);
    assert!(validator.is_manifold(&s).is_ok());
    assert!(validator.check_orientation(&s).is_err());
    assert!(validator.validate_shell(&s).is_err());
    let (m, s) = adjacent_pair(true);
    assert!(TopologyValidator::new(&m).validate_shell(&s).is_ok());
}

#[test]
fn hole_use_participates_in_non_manifold_edge_count() {
    let mut m = BRep::new();
    for p in [
        [-2., -2., 0.],
        [2., -2., 0.],
        [2., 2., 0.],
        [-2., 2., 0.],
        [-0.5, -0.5, 0.],
        [0.5, -0.5, 0.],
        [0.5, 0.5, 0.],
        [-0.5, 0.5, 0.],
        [0., 0., 1.],
        [0., 0., -1.],
    ] {
        vertex(&mut m, p);
    }
    let outer = face(&mut m, &[0, 1, 2, 3]);
    let hole = face(&mut m, &[4, 5, 6, 7]);
    let ring = m.faces[hole].outer_loop.clone();
    m.faces[outer].inner_loops.push(ring.clone());
    let mut faces = vec![outer];
    for top in [8, 9] {
        let a = m.add_edge(5, top);
        let b = m.add_edge(top, 4);
        faces.push(m.add_face(vec![ring[0], a, b]));
    }
    assert_eq!(
        TopologyValidator::new(&m).is_manifold(&Shell::new(faces)),
        Err(ValidationError::NonManifoldEdge(ring[0]))
    );
}

#[test]
fn open_disk_closed_claim_and_coincident_distinct_ids_keep_their_meanings() {
    let mut m = BRep::new();
    for _ in 0..2 {
        for p in [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]] {
            vertex(&mut m, p);
        }
    }
    let a = face(&mut m, &[0, 1, 2]);
    let b = face(&mut m, &[3, 4, 5]);
    let validator = TopologyValidator::new(&m);
    assert!(validator.validate_shell(&Shell::new(vec![a, b])).is_ok());
    assert!(
        matches!(validator.validate_shell(&Shell::new_closed(vec![a])),Err(ValidationError::NotClosed(edges)) if edges.len()==3)
    );
    assert!(validator.validate_shell(&Shell::new(vec![a, a])).is_err());
}

#[test]
fn empty_predicates_are_not_a_nonempty_shell_or_fake_mass_certificate() {
    let m = BRep::new();
    let shell = Shell::new(vec![]);
    let validator = TopologyValidator::new(&m);
    assert!(validator.is_manifold(&shell).is_ok());
    assert!(validator.check_orientation(&shell).is_ok());
    assert!(validator.validate_shell(&shell).is_err());
    assert!(validator.is_closed(&shell).is_err());
    assert_eq!(shell.boundary_edges(&m), Ok(vec![]));
    assert!(!shell.validate(&m));
    assert!(shell.measure(&m).is_err());
}
