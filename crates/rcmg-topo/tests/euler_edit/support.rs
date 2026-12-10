use rcmg_core::XYZ;
use rcmg_topo::BRep;
use std::collections::BTreeSet;
pub fn square() -> BRep {
    let mut m = BRep::new();
    for (x, y) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
        m.add_vertex(XYZ::new(x, y, 0.));
    }
    for (a, b) in [(0, 1), (1, 2), (2, 0), (2, 3), (3, 0)] {
        m.add_edge(a, b);
    }
    m.add_face(vec![0, 1, 2]);
    m.add_face(vec![2, 3, 4]);
    m
}
pub fn hole(m: &mut BRep) {
    let v = m.vertices.len();
    let e = m.edges.len();
    for (x, y) in [(0.65, 0.15), (0.65, 0.25), (0.85, 0.25), (0.85, 0.15)] {
        m.add_vertex(XYZ::new(x, y, 0.));
    }
    for i in 0..4 {
        m.add_edge(v + i, v + (i + 1) % 4);
    }
    m.faces[0].add_hole((e..e + 4).collect());
    m.rebuild_incidence(1000).unwrap();
}
pub fn snapshot(m: &BRep) -> String {
    format!("{m:?}")
}
/// 独立按全表扫描比较缓存与引用，环按连续边的唯一公共点/度数验证；不调用被测validator。
pub fn oracle(m: &BRep) {
    for (v, entry) in m.vertices.iter().enumerate() {
        let expected = m
            .edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.start == v || e.end == v)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        assert_eq!(entry.edges, expected);
    }
    let mut edge_faces = vec![Vec::new(); m.edges.len()];
    for (face, f) in m.faces.iter().enumerate() {
        for ring in std::iter::once(&f.outer_loop).chain(&f.inner_loops) {
            assert!(ring.len() >= 3);
            let mut vertices = BTreeSet::new();
            let mut edges = BTreeSet::new();
            for (i, &id) in ring.iter().enumerate() {
                assert!(edges.insert(id));
                let e = &m.edges[id];
                let next = &m.edges[ring[(i + 1) % ring.len()]];
                assert!(e.start < m.vertices.len() && e.end < m.vertices.len() && e.start != e.end);
                let common = [e.start, e.end]
                    .iter()
                    .filter(|&&v| v == next.start || v == next.end)
                    .count();
                assert_eq!(common, 1);
                vertices.extend([e.start, e.end]);
                edge_faces[id].push(face);
            }
            assert_eq!(vertices.len(), ring.len());
        }
    }
    for (id, e) in m.edges.iter().enumerate() {
        assert!(edge_faces[id].len() <= 2);
        assert_eq!(e.left_face, edge_faces[id].first().copied());
        assert_eq!(e.right_face, edge_faces[id].get(1).copied());
    }
}
