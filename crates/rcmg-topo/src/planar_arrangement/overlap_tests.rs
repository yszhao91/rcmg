//! 两端record、单几何atom及全部来源的公开Cache合同；不以V/E/F独自代替谱系。
mod area_tie;
mod capacity;
mod lifecycle;
use super::connections::adapter::*;
use super::*;
use alloc::{collections::BTreeSet, vec, vec::Vec};

fn rows() -> Vec<PlanarCurveInput<usize, Line>> {
    vec![
        input(10, [[0., 0.], [2., 0.]]),
        input(20, [[1., 0.], [3., 0.]]),
    ]
}
fn canonical(graph: &PlanarArrangement<usize>) -> Vec<usize> {
    graph
        .half_edges
        .iter()
        .enumerate()
        .filter_map(|(h, e)| (h < e.twin).then_some(h))
        .collect()
}
fn atom(graph: &PlanarArrangement<usize>, a: [f32; 2], b: [f32; 2]) -> usize {
    *canonical(graph)
        .iter()
        .find(|&&h| {
            let e = &graph.half_edges[h];
            let endpoints = [graph.nodes[e.origin].point, graph.nodes[e.target].point];
            endpoints == [a, b] || endpoints == [b, a]
        })
        .unwrap()
}
fn spans(graph: &PlanarArrangement<usize>, h: usize) -> Vec<(usize, f32, f32)> {
    graph
        .atom_sources(h)
        .unwrap()
        .map(|s| (*s.source_id, s.parameter_start, s.parameter_end))
        .collect()
}

#[test]
fn overlap_has_two_events_one_physical_atom_and_borrowed_reverse_spans() {
    for reversed in [false, true] {
        let mut rows = rows();
        if reversed {
            rows[1].curve.points.reverse();
        }
        let original = rows.iter().map(|r| r.curve.points).collect::<Vec<_>>();
        let cache = cache(rows.clone());
        let graph = cache.arrangement();
        no_errors(graph);
        assert_eq!(
            (
                graph.nodes.len(),
                graph.half_edges.len(),
                cache.component_count()
            ),
            (4, 6, 1)
        );
        assert!(validate_planar_arrangement(graph).is_valid());
        assert_eq!(graph.shared_source_spans.len(), 1);
        let h = atom(graph, [1., 0.], [2., 0.]);
        let twin = graph.half_edges[h].twin;
        let expected = if reversed {
            vec![(10, 0.5, 1.), (20, 1., 0.5)]
        } else {
            vec![(10, 0.5, 1.), (20, 0., 0.5)]
        };
        assert_eq!(spans(graph, h), expected);
        assert_eq!(
            spans(graph, twin),
            expected
                .iter()
                .map(|&(s, a, b)| (s, b, a))
                .collect::<Vec<_>>()
        );
        assert_eq!(spans(graph, h), expected, "第二次借用不能依赖已消费的缓存");
        let mut borrowed = graph.atom_sources(h).unwrap();
        assert_eq!(borrowed.len(), 2);
        borrowed.next().unwrap();
        assert_eq!(borrowed.len(), 1);
        borrowed.next().unwrap();
        assert_eq!(borrowed.len(), 0);
        assert!(borrowed.next().is_none());
        assert_eq!(graph.half_edges[h].source_id, 10);
        assert!(graph.atom_sources(usize::MAX).is_none());
        assert_eq!(
            rows.iter().map(|r| r.curve.points).collect::<Vec<_>>(),
            original
        );
        assert_eq!(
            canonical(graph)
                .iter()
                .filter(|&&e| graph.atom_sources(e).unwrap().len() == 1)
                .count(),
            2
        );
    }
}

#[test]
fn complete_duplicate_and_contained_segments_keep_one_geometry_and_all_endpoints() {
    for (other, count) in [
        ([[0., 0.], [2., 0.]], (2, 2)),
        ([[0.5, 0.], [1.5, 0.]], (4, 6)),
    ] {
        let rows = vec![input(20, [[0., 0.], [2., 0.]]), input(10, other)];
        let graph = cache(rows).arrangement().clone();
        no_errors(&graph);
        assert_eq!((graph.nodes.len(), graph.half_edges.len()), count);
        let h = canonical(&graph)
            .into_iter()
            .find(|&h| graph.atom_sources(h).unwrap().len() == 2)
            .unwrap();
        assert_eq!(graph.half_edges[h].source_id, 10);
        assert_eq!(
            spans(&graph, h).iter().map(|x| x.0).collect::<Vec<_>>(),
            [10, 20]
        );
    }
    // 三来源共享同一物理atom；侧表包含代表，不因代表交换遗漏旧来源。
    let graph = cache(vec![
        input(30, [[0., 0.], [2., 0.]]),
        input(20, [[0., 0.], [2., 0.]]),
        input(10, [[0., 0.], [2., 0.]]),
    ])
    .arrangement()
    .clone();
    no_errors(&graph);
    assert_eq!((graph.nodes.len(), graph.half_edges.len()), (2, 2));
    assert_eq!(
        spans(&graph, 0),
        vec![(10, 0., 1.), (20, 0., 1.), (30, 0., 1.)]
    );
}

#[test]
fn shared_boundary_cycle_faces_and_walls_see_all_sources_without_area_multiplication() {
    let cache = cache(vec![
        input(10, [[0., 0.], [2., 0.]]),
        input(20, [[2., 0.], [2., 1.]]),
        input(30, [[2., 1.], [0., 1.]]),
        input(40, [[0., 1.], [0., 0.]]),
        input(99, [[0.5, 0.], [1.5, 0.]]),
    ]);
    let graph = cache.arrangement();
    no_errors(graph);
    assert!(validate_planar_arrangement(graph).is_valid());
    assert_eq!(
        (graph.nodes.len(), graph.half_edges.len(), graph.faces.len()),
        (6, 12, 1)
    );
    assert_eq!(graph.faces[0].signed_area, 2.);
    assert_eq!(graph.faces[0].source_ids, [10, 20, 30, 40, 99]);
    assert!(
        graph
            .cycles
            .iter()
            .all(|c| c.source_ids == [10, 20, 30, 40, 99])
    );
    let mut walls: BTreeSet<_> = [10, 20, 30, 40].into_iter().collect();
    let shared = atom(graph, [0.5, 0.], [1.5, 0.]);
    let material = if graph.half_edges[shared].face == Some(0) {
        shared
    } else {
        graph.half_edges[shared].twin
    };
    assert_eq!(
        label_planar_face_owners(graph, &walls, &[(material, 7)], 100),
        Ok(vec![Some(7)])
    );
    walls.insert(99); // 非代表来源也是被消费过的真实wall，不可报unknownwall。
    assert_eq!(
        label_planar_face_owners(graph, &walls, &[(material, 7)], 100),
        Ok(vec![Some(7)])
    );
    let boundaries = planar_region_boundaries::<_, Line>(&[], graph, 100);
    assert!(boundaries.is_err(), "空source域不能为真实图冒领资格");
}
