use rcmg_core::XYZ;
use rcmg_topo::{BRep, BRepOperationError, Shell, Solid};
use std::collections::BTreeMap;

fn cube(b: &mut BRep, size: f32, offset: XYZ<f32>) -> Shell {
    let points = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [1., 1., 1.],
        [0., 1., 1.],
    ];
    let ids = points.map(|p| b.add_vertex(offset + XYZ::new(p[0], p[1], p[2]) * size));
    let mut edges = BTreeMap::new();
    let mut faces = Vec::new();
    for face in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ] {
        let mut ring = Vec::new();
        for i in 0..4 {
            let (a, c) = (ids[face[i]], ids[face[(i + 1) % 4]]);
            let key = if a < c { (a, c) } else { (c, a) };
            ring.push(*edges.entry(key).or_insert_with(|| b.add_edge(a, c)));
        }
        faces.push(b.add_face(ring));
    }
    Shell::new_closed(faces)
}
#[test]
fn actual_six_face_cube_and_cavity_use_one_mesh_owner() {
    let mut b = BRep::new();
    let outer = cube(&mut b, 4., XYZ::ZERO);
    let inner = cube(&mut b, 1., XYZ::splat(1.));
    let shells = [outer, inner];
    let solid = Solid::new(0);
    let m = solid.mass_properties(&shells, &b).unwrap();
    assert!((m.volume - 64.).abs() < 1e-12);
    assert!((m.surface_area - 96.).abs() < 1e-12);
    let mut solid = solid;
    solid.add_cavity(1);
    let m = solid.mass_properties(&shells, &b).unwrap();
    assert!((m.volume - 63.).abs() < 1e-12);
    assert!((m.surface_area - 102.).abs() < 1e-12);
    assert!((m.centroid.x - (128. - 1.5) / 63.).abs() < 1e-12);
}
#[test]
fn invalid_reference_and_duplicate_shell_are_explicit() {
    let mut b = BRep::new();
    let shell = cube(&mut b, 1., XYZ::ZERO);
    let shells = [shell];
    let mut solid = Solid::new(0);
    solid.add_cavity(0);
    assert!(!solid.validate(&shells, &b));
    assert_eq!(
        solid.volume(&shells, &b),
        Err(BRepOperationError::InvalidBoundary)
    );
    assert_eq!(
        Solid::new(9).volume(&shells, &b),
        Err(BRepOperationError::ShellNotFound(9))
    );
    assert!(Shell::new(vec![]).centroid(&b).is_err());
}

#[test]
fn two_closed_boxes_pinched_at_one_original_vertex_are_not_one_manifold_shell() {
    let mut b = BRep::new();
    let outer = cube(&mut b, 1., XYZ::ZERO);
    let other = cube(&mut b, 1., XYZ::splat(-1.));
    // 第二盒局部角6(原ID14)与第一盒原点相同，但显式共用ID才构成拓扑夹点。
    for edge in &mut b.edges {
        if edge.start == 14 {
            edge.start = 0;
        }
        if edge.end == 14 {
            edge.end = 0;
        }
    }
    let shell = Shell::new_closed(outer.faces.into_iter().chain(other.faces).collect());
    assert!(!shell.validate(&b));
    assert!(matches!(
        Solid::new(0).mass_properties(&[shell], &b),
        Err(BRepOperationError::NonManifoldVertex(0))
    ));
}
#[test]
fn holes_participate_in_boundary_and_bad_ids_are_not_silently_skipped() {
    let mut b = BRep::new();
    let mut shell = cube(&mut b, 1., XYZ::ZERO);
    shell.faces.push(999);
    assert_eq!(
        shell.boundary_edges(&b),
        Err(BRepOperationError::FaceNotFound(999))
    );
    assert!(!shell.validate(&b));
}
