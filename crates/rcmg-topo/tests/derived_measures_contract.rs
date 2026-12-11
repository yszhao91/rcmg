//! 原失败四样本，以新接口复验；原失败源码/日志另存。
extern crate rcmg_topo as topo;
fn ring(b: &mut topo::BRep, points: &[[f32; 2]]) -> Vec<usize> {
    let ids: Vec<_> = points
        .iter()
        .map(|p| {
            let v = b.add_vertex(Default::default());
            b.vertices[v].position.x = p[0];
            b.vertices[v].position.y = p[1];
            v
        })
        .collect();
    (0..ids.len())
        .map(|i| b.add_edge(ids[i], ids[(i + 1) % ids.len()]))
        .collect()
}
fn u() -> (topo::BRep, topo::Shell) {
    let mut b = topo::BRep::new();
    let e = ring(
        &mut b,
        &[
            [0., 0.],
            [4., 0.],
            [4., 4.],
            [3., 4.],
            [3., 1.],
            [1., 1.],
            [1., 4.],
            [0., 4.],
        ],
    );
    let f = b.add_face(e);
    (b, topo::Shell::new(vec![f]))
}
#[test]
fn concave_area() {
    let (b, s) = u();
    assert!((s.area(&b).unwrap() - 10.).abs() < 1e-5);
}
#[test]
fn area_weighted_centroid() {
    let (b, s) = u();
    assert!((s.centroid(&b).unwrap().y - 1.7).abs() < 1e-5);
}
#[test]
fn hole_is_subtracted() {
    let mut b = topo::BRep::new();
    let e = ring(&mut b, &[[0., 0.], [4., 0.], [4., 4.], [0., 4.]]);
    let f = b.add_face(e);
    let h = ring(&mut b, &[[1., 1.], [3., 1.], [3., 3.], [1., 3.]]);
    b.faces[f].add_hole(h);
    assert!((topo::Shell::new(vec![f]).area(&b).unwrap() - 12.).abs() < 1e-5);
}
#[test]
fn two_faces_are_not_a_cube() {
    let mut b = topo::BRep::new();
    let e = ring(&mut b, &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]);
    let a = b.add_face(e);
    let e = ring(&mut b, &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]);
    let c = b.add_face(e);
    for v in &mut b.vertices[4..] {
        v.position.z = 1.;
    }
    let s = [topo::Shell::new_closed(vec![a, c])];
    assert!(topo::Solid::new(0).volume(&s, &b).is_err());
}
