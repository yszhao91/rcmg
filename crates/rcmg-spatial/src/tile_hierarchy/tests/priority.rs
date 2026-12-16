//! 与独立全排序、解析球遮挡和已知裁剪立方体对照。
use super::*;
use rcmg_core::Mat4;
use rcmg_geometry::Frustum;

#[test]
fn two_slots_cover_both_roots_even_with_first_subtree_unloaded() {
    let data = tree();
    for limit in 0..=7 {
        let result = data
            .select(
                &[view()],
                TileSelectionBudget {
                    maximum_visited: 7,
                    maximum_requests: limit,
                },
                |i| i == 0,
                |_, _| true,
            )
            .unwrap();
        assert_eq!(result.requests, [1, 2, 3, 4, 5, 6][..limit.min(6)]);
        assert_eq!(result.budget_limited, limit < 6);
        assert_eq!(result.selected, [0]);
    }
}

fn focused_tree(eye: [f64; 3]) -> TileHierarchy {
    let mut nodes = vec![node(0, vec![1, 2, 3])];
    nodes[0].center = eye;
    nodes[0].radius = 10.;
    for (i, (x, error)) in [(3., 99.), (0.5, 1.), (1.25, 2.)].into_iter().enumerate() {
        let mut n = node(i + 1, vec![]);
        n.center = eye;
        n.center[0] += x;
        n.radius = 0.25;
        n.geometric_error = error;
        nodes.push(n);
    }
    TileHierarchy::new(nodes, 0).unwrap()
}

#[test]
fn foreground_precedes_larger_error_and_preserves_offscreen_coverage() {
    let focus = TileFocus {
        relative_frustum: Some(Frustum::from_matrix(Mat4::identity())),
        opaque_radius_m: None,
    };
    let v = TileView {
        position: [1e10, 0., 0.],
        projection: TileProjection::Orthographic { vertical_size: 8. },
        ..view()
    };
    let data = focused_tree(v.position);
    let select = |views: &[TileView], focus: &[TileFocus], cap| {
        data.select_focused(
            views,
            focus,
            TileSelectionBudget {
                maximum_visited: 4,
                maximum_requests: cap,
            },
            |i| i == 0,
            |_, _| true,
        )
    };
    let first = select(&[v], &[focus], 3).unwrap();
    assert_eq!(first.requests, [3, 2, 1]); // 3 恰好与边相切
    assert_eq!(first.selected, [0]);
    assert_eq!(select(&[v], &[focus], 1).unwrap().requests, [3]);
    let other = TileView {
        position: [1e10 + 3., 0., 0.],
        ..v
    };
    for views in [[v, other], [other, v]] {
        assert_eq!(select(&views, &[focus, focus], 1).unwrap().requests, [1]);
    }
    assert!(select(&[v, other], &[focus], 1).is_err());
    assert!(
        select(
            &[v],
            &[TileFocus {
                opaque_radius_m: Some(f64::NAN),
                ..focus
            }],
            1
        )
        .is_err()
    );
}

#[test]
fn horizon_uses_whole_sphere_and_keeps_tangent_and_orthographic() {
    let f = TileFocus {
        opaque_radius_m: Some(3.),
        relative_frustum: None,
    };
    let v = view();
    let h = f.prepare(&v).unwrap();
    let mut n = node(1, vec![]);
    n.center = [0., 0., -3.];
    assert!(!h.foreground(&n));
    n.center = [0., 0., 3.];
    assert!(h.foreground(&n));
    // 切锥半角正弦为 3/5。轴向 7 m、径向 4 m、半径 1 m，球恰好擦边。
    n.center = [4., 0., -2.];
    assert!(h.foreground(&n));
    n.center[0] -= 0.01;
    assert!(!h.foreground(&n));
    assert!(
        f.prepare(&TileView {
            projection: TileProjection::Orthographic { vertical_size: 5. },
            ..v
        })
        .unwrap()
        .foreground(&n)
    );
    assert!(
        f.prepare(&TileView {
            position: [0.; 3],
            ..v
        })
        .unwrap()
        .foreground(&n)
    );
    // 独立射线 oracle，线段到球心最近点严格在内球外时，点绝不能被降权。
    n.radius = 0.;
    for z in -12..=12 {
        for x in 0..=18 {
            let (a, b) = (f64::from(x) / 3., f64::from(z) / 3.);
            n.center = [a, 0., b];
            let t = (5. * (5. - b) / (a * a + (5. - b) * (5. - b))).clamp(0., 1.);
            let closest = (a * t) * (a * t) + (5. + (b - 5.) * t) * (5. + (b - 5.) * t);
            if closest > 9. + 1e-10 {
                assert!(h.foreground(&n));
            }
        }
    }
}

#[test]
fn capped_heap_equals_global_sort_for_permuted_ties_and_all_capacities() {
    let mut nodes = vec![node(0, (1..=257).rev().collect())];
    for i in 1..=257 {
        let mut item = node(i, vec![]);
        item.geometric_error = ((i * 67) % 23) as f64;
        nodes.push(item);
    }
    let data = TileHierarchy::new(nodes, 0).unwrap();
    let mut expected: Vec<_> = (1..=257).collect();
    expected.sort_by_key(|i| core::cmp::Reverse((i * 67) % 23));
    let v = TileView {
        projection: TileProjection::Orthographic {
            vertical_size: 100.,
        },
        ..view()
    };
    for cap in 0..=257 {
        let out = data
            .select(
                &[v],
                TileSelectionBudget {
                    maximum_visited: 258,
                    maximum_requests: cap,
                },
                |i| i == 0,
                |_, _| true,
            )
            .unwrap();
        assert_eq!(out.requests, &expected[..cap]);
    }
}

#[test]
fn visible_cut_keeps_tangents_near_and_all_views_without_waiting_for_hidden_siblings() {
    let focus = TileFocus {
        relative_frustum: Some(Frustum::from_matrix(Mat4::identity())),
        opaque_radius_m: None,
    };
    let v = TileView {
        position: [1e10, 0., 0.],
        projection: TileProjection::Orthographic { vertical_size: 8. },
        ..view()
    };
    let data = focused_tree(v.position);
    let cut = |keep, missing| {
        data.select_visible(&[v], &[focus], Default::default(), |i| i != missing, keep)
    };
    let visible = cut(0., 1).unwrap();
    assert_eq!(visible.selected, [2, 3]);
    assert!(visible.complete && visible.requests.is_empty());
    let waiting = cut(2.75, 1).unwrap();
    assert_eq!(waiting.requests, [1]);
    assert_eq!(waiting.selected, [0]);
    assert_eq!(cut(0., 3).unwrap().selected, [0]);
    let other = TileView {
        position: [1e10 + 3., 0., 0.],
        ..v
    };
    for views in [[v, other], [other, v]] {
        let both = data
            .select_visible(&views, &[focus, focus], Default::default(), |_| true, 0.)
            .unwrap();
        assert_eq!(both.selected, [1, 2, 3]);
    }
    for bad in [-1., f64::NAN, f64::INFINITY] {
        assert!(cut(bad, 0).is_err());
    }
    assert!(
        data.select_visible(&[v], &[], Default::default(), |_| true, 0.)
            .is_err()
    );
}

#[test]
fn occluded_subtree_does_not_touch_readiness_or_steal_a_request() {
    let focus = TileFocus {
        opaque_radius_m: Some(3.),
        relative_frustum: None,
    };
    let mut root = node(0, vec![1, 2]);
    root.radius = 6.;
    let mut back = node(1, vec![]);
    back.center[2] = -4.;
    let mut front = node(2, vec![]);
    front.center[2] = 4.;
    let data = TileHierarchy::new(vec![root, back, front], 0).unwrap();
    let cut = data
        .select_visible(
            &[view()],
            &[focus],
            Default::default(),
            |i| {
                assert_ne!(i, 1);
                i == 0
            },
            0.,
        )
        .unwrap();
    assert_eq!(cut.selected, [0]);
    assert_eq!(cut.requests, [2]);
}
