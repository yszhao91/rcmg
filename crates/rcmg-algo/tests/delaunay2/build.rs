use super::oracle::{data, verify};
use rcmg_algo::delaunay2::*;
use rcmg_core::XY;

#[test]
fn low_dimensions_preserve_real_edges_and_queries() {
    let mut dt = Delaunay2::from_points(&[], DelaunayOptions::default()).unwrap();
    assert_eq!(verify(&dt).dimension, DelaunayDimension::Empty);
    assert_eq!(dt.locate(XY::new(0., 0.)).unwrap(), DelaunayLocation::Empty);
    assert!(dt.nearest(XY::new(1., 1.)).unwrap().is_none());
    dt.insert(u64::MAX, XY::new(-0., 0.)).unwrap();
    assert_eq!(verify(&dt).hull.len(), 1);
    assert_eq!(
        dt.locate(XY::new(1., 0.)).unwrap(),
        DelaunayLocation::OutsidePoint(u64::MAX)
    );
    dt.insert(1, XY::new(0., 0.)).unwrap();
    dt.insert(2, XY::new(2., 0.)).unwrap();
    dt.insert(3, XY::new(1., 0.)).unwrap();
    let s = verify(&dt);
    assert_eq!(s.dimension, DelaunayDimension::Line);
    assert_eq!(s.edges.len(), 2);
    assert_eq!(s.hull.len(), 2);
    assert_eq!(
        dt.site(1).unwrap().source_ids().collect::<Vec<_>>(),
        vec![1, u64::MAX]
    );
    assert_eq!(
        dt.original_points()
            .find(|(id, _)| *id == u64::MAX)
            .unwrap()
            .1
            .x
            .to_bits(),
        (-0.0f64).to_bits()
    );
    assert!(matches!(
        dt.locate(XY::new(0.5, 0.)).unwrap(),
        DelaunayLocation::Edge(_)
    ));
    assert!(matches!(
        dt.locate(XY::new(0.5, 1.)).unwrap(),
        DelaunayLocation::OutsideHull(_)
    ));
    let mut neighbors = dt
        .neighbors(3)
        .unwrap()
        .map(|v| v.representative())
        .collect::<Vec<_>>();
    neighbors.sort();
    assert_eq!(neighbors, vec![1, 2]);
}
#[test]
fn strategies_and_independent_empty_circle_adjacency_area() {
    for strategy in [
        DelaunayBuildStrategy::Incremental,
        DelaunayBuildStrategy::AxisSorted,
        DelaunayBuildStrategy::Bulk,
    ] {
        for seed in 0..8 {
            let points = data(seed, 64);
            let dt = Delaunay2::from_points(
                &points,
                DelaunayOptions {
                    strategy,
                    ..Default::default()
                },
            )
            .unwrap();
            verify(&dt);
            for &(_, q) in points.iter().step_by(7) {
                assert_eq!(dt.nearest(q).unwrap().unwrap().point_m(), q);
            }
            let q = XY::new(2.2345, -3.4321);
            let p = dt.nearest(q).unwrap().unwrap().point_m();
            let dist = |p: XY<f64>| (p.x - q.x).powi(2) + (p.y - q.y).powi(2);
            assert_eq!(
                dist(p),
                points
                    .iter()
                    .map(|(_, p)| dist(*p))
                    .min_by(f64::total_cmp)
                    .unwrap()
            );
        }
    }
}
#[test]
fn cocircular_and_large_translation_do_not_jitter_author_points() {
    for (scale, shift) in [(1.0, 0.0), (0.25, 1e12), (1e-30, 0.0)] {
        let points = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
            .into_iter()
            .enumerate()
            .map(|(i, (x, y))| (i as u64, XY::new(shift + scale * x, shift + scale * y)))
            .collect::<Vec<_>>();
        let dt = Delaunay2::from_points(&points, DelaunayOptions::default()).unwrap();
        let s = verify(&dt);
        assert_eq!(s.triangles.len(), 2);
        assert_eq!(dt.original_points().collect::<Vec<_>>(), points);
    }
}
#[test]
fn illegal_numeric_ids_and_capacity_are_explicit() {
    for p in [XY::new(f64::NAN, 0.), XY::new(f64::INFINITY, 0.)] {
        assert!(matches!(
            Delaunay2::from_points(&[(0, p)], Default::default()),
            Err(DelaunayError::NonFinite)
        ));
    }
    for x in [1e100, 1e-100] {
        assert!(matches!(
            Delaunay2::from_points(&[(0, XY::new(x, 0.))], Default::default()),
            Err(DelaunayError::NumericRange)
        ));
    }
    assert!(matches!(
        Delaunay2::from_points(
            &[(3, XY::new(0., 0.)), (3, XY::new(1., 0.))],
            Default::default()
        ),
        Err(DelaunayError::DuplicateSource(3))
    ));
    let points = data(4, 16);
    assert!(matches!(
        Delaunay2::from_points(
            &points,
            DelaunayOptions {
                max_sources: 15,
                ..Default::default()
            }
        ),
        Err(DelaunayError::Capacity)
    ));
    assert!(matches!(
        Delaunay2::from_points(
            &points,
            DelaunayOptions {
                max_sites: 15,
                ..Default::default()
            }
        ),
        Err(DelaunayError::Capacity)
    ));
    assert!(matches!(
        Delaunay2::from_points_with(&points, Default::default(), |n| n < 4),
        Err(DelaunayError::Cancelled)
    ));
    let dt = Delaunay2::from_points(&points, Default::default()).unwrap();
    let before = verify(&dt);
    assert!(matches!(dt.snapshot(1), Err(DelaunayError::Capacity)));
    assert!(matches!(
        dt.snapshot_with(10000, |n| n < 10),
        Err(DelaunayError::Cancelled)
    ));
    assert_eq!(verify(&dt), before);
}
