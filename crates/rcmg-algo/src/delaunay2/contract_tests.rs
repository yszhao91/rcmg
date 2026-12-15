//! 私有极限状态与大量同点来源；公共输入路径另由集成测试覆盖。
use super::*;
use rcmg_core::{XY, revision::RevisionId};
#[test]
fn revision_exhaustion_cannot_wrap_or_mutate_author_data() {
    let mut owner = Delaunay2::from_points(&[(0, XY::new(-0., 0.))], Default::default()).unwrap();
    owner.revision = RevisionId::new(u64::MAX);
    let before = owner.snapshot(100).unwrap();
    assert_eq!(
        owner.move_point(0, XY::new(-0., 0.)).unwrap().mode,
        DelaunayEditMode::Unchanged
    );
    assert_eq!(
        owner.move_point(0, XY::new(0., 0.)).unwrap_err(),
        DelaunayError::RevisionExhausted
    );
    assert_eq!(
        owner.insert(1, XY::new(1., 1.)).unwrap_err(),
        DelaunayError::RevisionExhausted
    );
    assert_eq!(
        owner.remove(0).unwrap_err(),
        DelaunayError::RevisionExhausted
    );
    assert_eq!(owner.snapshot(100).unwrap(), before);
    assert_eq!(owner.authors[&0].x.to_bits(), (-0.0f64).to_bits());
}
#[test]
fn local_and_rebuild_work_exhaustion_leave_previous_snapshot() {
    for limit in [0, 2048] {
        let mut owner = Delaunay2::from_points(
            &[
                (0, XY::new(0., 0.)),
                (1, XY::new(1., 0.)),
                (2, XY::new(0., 1.)),
            ],
            Default::default(),
        )
        .unwrap();
        owner.options.max_local_star_degree = limit;
        owner.options.max_work = 3;
        let before = owner.snapshot(1000).unwrap();
        assert_eq!(
            owner.move_point(0, XY::new(5., 5.)).unwrap_err(),
            DelaunayError::Capacity
        );
        assert_eq!(owner.snapshot(1000).unwrap(), before);
    }
}
#[test]
fn ten_thousand_reversed_duplicate_sources_do_not_allocate_ten_thousand_sites() {
    let input: alloc::vec::Vec<_> = (0..10000).rev().map(|id| (id, XY::new(-0., 0.))).collect();
    let mut owner = Delaunay2::from_points(&input, Default::default()).unwrap();
    assert_eq!(owner.site_count(), 1);
    assert_eq!(owner.source_count(), 10000);
    assert!(owner.site(500).unwrap().source_ids().eq(0..10000));
    // 删除重复来源只改cohort，不遍历全图；一项公开工作预算足够。
    owner.options.max_work = 1;
    let r = owner.remove(500).unwrap();
    assert_eq!(r.mode, DelaunayEditMode::SourcesOnly);
    assert_eq!(r.work_units, 1);
    assert_eq!(owner.site_count(), 1);
    assert_eq!(owner.source_count(), 9999);
    assert!(
        owner
            .site(0)
            .unwrap()
            .source_ids()
            .eq((0..10000).filter(|id| *id != 500))
    );
}

// 不排序插入次序。退化网格、细长带、圆周及精度跨度均对照同序的无提示插入。
#[test]
fn hinted_insert_keeps_reference_cohorts_and_triangulation() {
    use spade::Triangulation;
    for family in 0..4 {
        let data: alloc::vec::Vec<_> = (0..1024)
            .map(|id| {
                let j = id * 773 % 1024;
                let x = j as f64;
                let p = match family {
                    0 => XY::new((j % 32) as f64, (j / 32) as f64),
                    1 => XY::new(x, 1e-6 * x + 1e-9 * ((j % 2) as f64)),
                    2 => XY::new(x.cos(), x.sin()),
                    _ => XY::new((j % 17) as f64 * 1e-9, (j % 21) as f64 * 1e6),
                };
                (id, p)
            })
            .collect();
        let mut graph = Delaunay2::from_points(&data, Default::default()).unwrap();
        let expected = graph.snapshot(1_000_000).unwrap();
        let mut raw = Backend::new();
        for v in graph.backend.vertices() {
            raw.insert(v.data().clone()).unwrap();
        }
        graph.backend = raw;
        let actual = graph.snapshot(1_000_000).unwrap();
        assert_eq!(canonical(actual), canonical(expected), "family {family}");
    }
}

// 面和半边编号只在快照内有效。统一循环起点和枚举次序，同时改写每条半边的对偶编号。
// 站点、来源、三角朝向、凸包方向和边界关系仍逐项比较。
fn canonical(mut s: DelaunaySnapshot) -> DelaunaySnapshot {
    for edge in &mut s.edges {
        edge.sort_unstable();
    }
    s.edges.sort_unstable();
    let first = s.hull.iter().enumerate().min_by_key(|(_, v)| *v).unwrap().0;
    s.hull.rotate_left(first);
    let mut faces: alloc::vec::Vec<_> = s
        .triangles
        .iter()
        .copied()
        .enumerate()
        .map(|(i, mut t)| {
            let k = t.iter().position(|v| v == t.iter().min().unwrap()).unwrap();
            t.rotate_left(k);
            (t, i, k)
        })
        .collect();
    faces.sort_unstable();
    let mut remap = alloc::vec![0; s.opposite_halfedges.len()];
    for (f, (t, old, k)) in faces.into_iter().enumerate() {
        s.triangles[f] = t;
        for e in 0..3 {
            remap[3 * old + (e + k) % 3] = 3 * f + e;
        }
    }
    for (old, other) in s.opposite_halfedges.clone().into_iter().enumerate() {
        s.opposite_halfedges[remap[old]] = other.map(|id| remap[id as usize] as u32);
    }
    s
}
