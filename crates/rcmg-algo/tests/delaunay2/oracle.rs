use rcmg_algo::delaunay2::{Delaunay2, DelaunayDimension, DelaunaySnapshot};
use rcmg_core::XY;
use rcmg_geometry::predicates::{incircle, orient2d};
use std::collections::BTreeSet;

pub fn verify(owner: &Delaunay2) -> DelaunaySnapshot {
    let s = owner.snapshot(10_000_000).unwrap();
    let n = s.points_m.len();
    assert_eq!(s.source_ids.len(), owner.source_count());
    assert_eq!(s.opposite_halfedges.len(), 3 * s.triangles.len());
    let ids: BTreeSet<_> = s.source_ids.iter().copied().collect();
    assert_eq!(ids.len(), s.source_ids.len());
    assert_eq!(ids, owner.original_points().map(|(id, _)| id).collect());
    let mut previous = 0;
    for (i, &end) in s.source_ends.iter().enumerate() {
        assert!(end as usize > previous);
        let cohort = &s.source_ids[previous..end as usize];
        assert!(cohort.windows(2).all(|w| w[0] < w[1]));
        for &id in cohort {
            assert_eq!(owner.site(id).unwrap().point_m(), s.points_m[i]);
        }
        previous = end as usize;
    }
    let edges: BTreeSet<_> = s
        .edges
        .iter()
        .map(|&[a, b]| {
            assert!(a != b && (a as usize) < n && (b as usize) < n);
            if a < b { [a, b] } else { [b, a] }
        })
        .collect();
    assert_eq!(edges.len(), s.edges.len());
    for (f, &[a, b, c]) in s.triangles.iter().enumerate() {
        let [pa, pb, pc] = [a, b, c].map(|v| {
            let p = s.points_m[v as usize];
            [p.x, p.y]
        });
        assert!(orient2d(pa, pb, pc) > 0.0, "CCW triangle");
        for (i, p) in s.points_m.iter().enumerate() {
            if ![a as usize, b as usize, c as usize].contains(&i) {
                assert!(incircle(pa, pb, pc, [p.x, p.y]) <= 0.0, "empty circle");
            }
        }
        for (side, (from, to)) in [(a, b), (b, c), (c, a)].into_iter().enumerate() {
            assert!(edges.contains(&if from < to { [from, to] } else { [to, from] }));
            if let Some(opposite) = s.opposite_halfedges[3 * f + side] {
                assert_eq!(
                    s.opposite_halfedges[opposite as usize],
                    Some((3 * f + side) as u32)
                );
                let other = s.triangles[opposite as usize / 3];
                let k = opposite as usize % 3;
                assert_eq!([other[k], other[(k + 1) % 3]], [to, from]);
            }
        }
    }
    if s.dimension == DelaunayDimension::Plane {
        assert_eq!(s.triangles.len(), 2 * n - 2 - s.hull.len());
        assert_eq!(s.edges.len(), 3 * n - 3 - s.hull.len());
        let base = s.points_m[s.hull[0] as usize];
        let area = |a: XY<f64>, b: XY<f64>| {
            (a.x - base.x) * (b.y - base.y) - (a.y - base.y) * (b.x - base.x)
        };
        let hull: f64 = s
            .hull
            .iter()
            .zip(s.hull.iter().cycle().skip(1))
            .map(|(&a, &b)| area(s.points_m[a as usize], s.points_m[b as usize]))
            .sum();
        let tris: f64 = s
            .triangles
            .iter()
            .map(|&[a, b, c]| {
                area(s.points_m[a as usize], s.points_m[b as usize])
                    + area(s.points_m[b as usize], s.points_m[c as usize])
                    + area(s.points_m[c as usize], s.points_m[a as usize])
            })
            .sum();
        assert!(hull > 0.0);
        assert!((tris - hull).abs() <= hull.abs() * 1e-12);
    }
    s
}
pub fn data(seed: u64, n: usize) -> Vec<(u64, XY<f64>)> {
    let mut state = seed;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..n)
        .map(|i| {
            (
                i as u64,
                XY::new(20.0 * next() - 10.0, 20.0 * next() - 10.0),
            )
        })
        .collect()
}
