//! 原拓扑walk顺序及共点净孔；无测试求交器/坐标next猜测，保原bridge/bare-bowtie规格。
use super::*;
use alloc::collections::BTreeSet;
fn audit(graph: &PlanarArrangement<usize>, regions: &[PlanarRegionBoundary]) {
    let mut seen = BTreeSet::new();
    for region in regions {
        for ring in core::iter::once(&region.outer).chain(&region.inner) {
            let mut vertices = BTreeSet::new();
            for (at, &half) in ring.iter().enumerate() {
                assert!(seen.insert(half), "任何净half只能出现一次");
                let e = &graph.half_edges[half];
                assert!(vertices.insert(e.origin), "拆成的单环内部不重复真实node");
                assert_eq!(
                    e.target,
                    graph.half_edges[ring[(at + 1) % ring.len()]].origin
                );
            }
        }
    }
    // 每个真正材料分界有界侧都必须覆盖；不把外域无界侧误加到结果。
    for (at, h) in graph.half_edges.iter().enumerate() {
        if h.face.is_some() && graph.half_edges[h.twin].face != h.face {
            assert!(seen.contains(&at), "原材料净边不能遗失");
        }
    }
}
fn shared_holes() -> Vec<[[f32; 2]; 2]> {
    let mut pairs = square(-3., 3.).to_vec();
    for ring in [
        [[0., 0.], [1., 1.], [0., 2.]],
        [[0., 0.], [2., 0.], [1., -1.]],
        [[0., 0.], [-1., -1.], [-2., 1.]],
    ] {
        for i in 0..ring.len() {
            pairs.push([ring[i], ring[(i + 1) % ring.len()]]);
        }
    }
    pairs
}
#[test]
fn surrounding_material_keeps_three_point_touch_holes_for_every_original_cycle_rotation() {
    for reverse in [false, true] {
        let mut pairs = shared_holes();
        if reverse {
            for pair in &mut pairs {
                pair.reverse();
            }
        }
        let inputs = input(&pairs);
        let graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
        assert!(graph.diagnostics.is_empty(), "{:?}", graph.diagnostics);
        assert_eq!(graph.faces.len(), 4);
        let rotations = graph
            .cycles
            .iter()
            .map(|c| c.half_edge_ids.len())
            .max()
            .unwrap();
        for offset in 0..rotations {
            let mut rotated = graph.clone();
            for cycle in &mut rotated.cycles {
                let at = offset % cycle.half_edge_ids.len();
                cycle.half_edge_ids.rotate_left(at);
                cycle.node_ids.rotate_left(at);
            }
            let before = rotated.clone();
            let regions = planar_region_boundaries(&inputs, &rotated, 4096).unwrap();
            assert_eq!(regions.len(), 4);
            assert_eq!(regions.iter().filter(|r| r.inner.len() == 3).count(), 1);
            assert_eq!(regions.iter().filter(|r| r.inner.is_empty()).count(), 3);
            assert_eq!(
                rotated.faces.iter().map(|f| f.signed_area).sum::<f32>(),
                36.
            );
            audit(&rotated, &regions);
            assert_eq!(rotated, before, "分环不改原图/来源/next");
        }
    }
}
#[test]
fn outer_hole_point_touch_uses_the_original_walk_and_bad_order_or_links_stay_rejected() {
    let pairs = square(-2., 2.)
        .into_iter()
        .chain([
            [[-2., -2.], [-1., 0.]],
            [[-1., 0.], [0., -1.]],
            [[0., -1.], [-2., -2.]],
        ])
        .collect::<Vec<_>>();
    let inputs = input(&pairs);
    let graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
    assert!(graph.diagnostics.is_empty());
    let regions = planar_region_boundaries(&inputs, &graph, 4096).unwrap();
    assert_eq!(regions.len(), 2);
    assert_eq!(regions.iter().filter(|r| r.inner.len() == 1).count(), 1);
    audit(&graph, &regions);
    let mut bad = graph.clone();
    let cycle = bad
        .cycles
        .iter_mut()
        .find(|c| c.half_edge_ids.len() > 3)
        .unwrap();
    cycle.half_edge_ids.swap(0, 1);
    assert_eq!(
        planar_region_boundaries(&inputs, &bad, 4096),
        Err(PlanarRegionBoundaryError::Uncertified)
    );
    let mut bad = graph.clone();
    let walk = &graph
        .cycles
        .iter()
        .find(|c| c.half_edge_ids.len() > 3)
        .unwrap()
        .half_edge_ids;
    let (a, b) = (walk[0], walk[1]);
    let (na, nb) = (
        bad.half_edges[a].next.unwrap(),
        bad.half_edges[b].next.unwrap(),
    );
    bad.half_edges[a].next = Some(nb);
    bad.half_edges[b].next = Some(na);
    bad.half_edges[na].previous = Some(b);
    bad.half_edges[nb].previous = Some(a);
    assert_eq!(
        planar_region_boundaries(&inputs, &bad, 4096),
        Err(PlanarRegionBoundaryError::Uncertified)
    );
    let mut bad = graph.clone();
    bad.half_edges[0].twin = 0;
    assert_eq!(
        planar_region_boundaries(&inputs, &bad, 4096),
        Err(PlanarRegionBoundaryError::Uncertified)
    );
    assert_eq!(
        planar_region_boundaries(&inputs, &graph, 1),
        Err(PlanarRegionBoundaryError::Budget)
    );
}
