use super::oracle::{data, verify};
use rcmg_algo::delaunay2::*;
use rcmg_core::XY;

#[test]
fn source_cohorts_moves_and_swapped_backend_handles() {
    let mut dt = Delaunay2::from_points(&data(5, 12), Default::default()).unwrap();
    let p = dt.site(3).unwrap().point_m();
    let r = dt.insert(u64::MAX, p).unwrap();
    assert_eq!(r.mode, DelaunayEditMode::SourcesOnly);
    assert_eq!(dt.site(3).unwrap().source_count(), 2);
    dt.remove(3).unwrap();
    assert_eq!(dt.site(u64::MAX).unwrap().source_count(), 1);
    let q = dt.site(8).unwrap().point_m();
    dt.move_point(u64::MAX, q).unwrap();
    assert_eq!(dt.site(8).unwrap().source_count(), 2);
    dt.move_point(u64::MAX, XY::new(50., 50.)).unwrap();
    assert_eq!(dt.site(8).unwrap().source_count(), 1);
    let before = verify(&dt);
    let r = dt.move_point(u64::MAX, XY::new(50., 50.)).unwrap();
    assert_eq!(r.mode, DelaunayEditMode::Unchanged);
    assert_eq!(verify(&dt), before);
    dt.insert(500, XY::new(-0., 0.)).unwrap();
    let r = dt.move_point(500, XY::new(0., -0.)).unwrap();
    assert_eq!(r.mode, DelaunayEditMode::SourcesOnly);
    assert_ne!(r.before, r.after);
    verify(&dt);
}
#[test]
fn edited_graph_matches_rebuild_and_independent_oracles() {
    let mut dt = Delaunay2::from_points(&data(17, 24), Default::default()).unwrap();
    for (i, (_, p)) in data(7, 64).into_iter().enumerate() {
        let id = (i % 24) as u64;
        if i % 5 == 0 {
            dt.remove(id).unwrap();
            dt.insert(id, p).unwrap();
        } else {
            dt.move_point(id, p).unwrap();
        }
        let s = verify(&dt);
        let input = dt.original_points().collect::<Vec<_>>();
        let other = Delaunay2::from_points(&input, Default::default()).unwrap();
        let t = verify(&other);
        assert_eq!(s.points_m.len(), t.points_m.len());
        assert_eq!(s.triangles.len(), t.triangles.len());
        let edges = |s: &DelaunaySnapshot| {
            let id = |v: u32| {
                s.source_ids[if v == 0 {
                    0
                } else {
                    s.source_ends[v as usize - 1] as usize
                }]
            };
            let mut e = s
                .edges
                .iter()
                .map(|&[a, b]| {
                    let (a, b) = (id(a), id(b));
                    if a < b { [a, b] } else { [b, a] }
                })
                .collect::<Vec<_>>();
            e.sort();
            e
        };
        assert_eq!(edges(&s), edges(&t));
    }
}
#[test]
fn rejected_or_cancelled_edits_preserve_every_observable() {
    let mut dt = Delaunay2::from_points(&data(8, 16), Default::default()).unwrap();
    let before = verify(&dt);
    let input = dt.original_points().collect::<Vec<_>>();
    assert_eq!(
        dt.insert(0, XY::new(1., 1.)).unwrap_err(),
        DelaunayError::DuplicateSource(0)
    );
    assert_eq!(
        dt.remove(100).unwrap_err(),
        DelaunayError::MissingSource(100)
    );
    assert_eq!(
        dt.move_point(0, XY::new(f64::NAN, 0.)).unwrap_err(),
        DelaunayError::NonFinite
    );
    for limit in 0..4 {
        assert_eq!(
            dt.move_point_with(0, XY::new(20., 20.), |n| n < limit)
                .unwrap_err(),
            DelaunayError::Cancelled
        );
        assert_eq!(verify(&dt), before);
    }
    assert_eq!(dt.original_points().collect::<Vec<_>>(), input);
}
#[test]
fn high_degree_fallback_is_observable_and_atomic_on_cancel() {
    let mut dt = Delaunay2::from_points(
        &data(9, 32),
        DelaunayOptions {
            max_local_star_degree: 0,
            ..Default::default()
        },
    )
    .unwrap();
    let before = verify(&dt);
    let mut calls = 0;
    assert_eq!(
        dt.move_point_with(0, XY::new(20., 20.), |_| {
            calls += 1;
            calls < 12
        })
        .unwrap_err(),
        DelaunayError::Cancelled
    );
    assert_eq!(verify(&dt), before);
    let r = dt.move_point(0, XY::new(20., 20.)).unwrap();
    assert_eq!(r.mode, DelaunayEditMode::Rebuilt);
    assert!(r.old_degree > 0);
    assert!(r.work_units > 32);
    verify(&dt);
    let r = dt.remove(0).unwrap();
    assert_eq!(r.mode, DelaunayEditMode::Rebuilt);
    verify(&dt);
}
#[test]
fn final_site_capacity_allows_same_size_move_but_not_extra_site() {
    let mut dt = Delaunay2::from_points(
        &data(9, 4),
        DelaunayOptions {
            max_sites: 4,
            max_sources: 6,
            ..Default::default()
        },
    )
    .unwrap();
    dt.move_point(0, XY::new(10., 10.)).unwrap();
    let before = verify(&dt);
    assert_eq!(
        dt.insert(9, XY::new(20., 20.)).unwrap_err(),
        DelaunayError::Capacity
    );
    assert_eq!(verify(&dt), before);
    let p = dt.site(0).unwrap().point_m();
    dt.insert(9, p).unwrap();
    assert_eq!(dt.site_count(), 4);
    assert_eq!(dt.source_count(), 5);
    verify(&dt);
}
