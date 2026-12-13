use super::oracle::data;
use rcmg_algo::delaunay2::{Delaunay2, DelaunayError, voronoi::*};
use rcmg_core::XY;

fn dual(points: &[(u64, XY<f64>)]) -> VoronoiSnapshot {
    Delaunay2::from_points(points, Default::default())
        .unwrap()
        .voronoi()
        .snapshot(1000000)
        .unwrap()
}
#[test]
fn low_dimensional_duals_have_no_fake_vertices_or_closed_cells() {
    let empty = dual(&[]);
    assert!(empty.vertices.is_empty() && empty.cell_ends.is_empty());
    let point = dual(&[(0, XY::new(1., 2.)), (1, XY::new(1., 2.))]);
    assert_eq!(point.cell_kinds, vec![VoronoiCellKind::WholePlane]);
    assert!(point.incidences.is_empty());
    assert_eq!(point.primal.source_ids, vec![0, 1]);
    let line = dual(&[
        (0, XY::new(0., 0.)),
        (1, XY::new(1., 0.)),
        (2, XY::new(2., 0.)),
    ]);
    assert!(line.vertices.is_empty());
    assert_eq!(line.dual_edges.len(), 2);
    assert_eq!(line.incidences.len(), 4);
    assert!(
        line.cell_kinds
            .iter()
            .all(|kind| *kind == VoronoiCellKind::Unbounded)
    );
    for edge in line.dual_edges {
        let VoronoiEdgeGeometry::Line {
            origin_m,
            direction_m,
        } = edge.geometry
        else {
            panic!("line-dimension dual must be infinite line")
        };
        assert!(origin_m.x == 0.5 || origin_m.x == 1.5);
        assert_eq!(direction_m.x, 0.);
        assert_ne!(direction_m.y, 0.);
    }
}
#[test]
fn cocircular_zero_length_is_explicit_and_keeps_both_triangles() {
    let s = dual(&[
        (0, XY::new(-1., -1.)),
        (1, XY::new(1., -1.)),
        (2, XY::new(1., 1.)),
        (3, XY::new(-1., 1.)),
    ]);
    assert_eq!(s.vertices.len(), 2);
    assert_eq!(s.dual_edges.iter().filter(|e| e.zero_length).count(), 1);
    assert_eq!(
        s.dual_edges
            .iter()
            .filter(|e| matches!(e.geometry, VoronoiEdgeGeometry::Ray { .. }))
            .count(),
        4
    );
    assert!(
        s.vertices
            .iter()
            .all(|v| v.bounds_m.iter().all(|b| b.contains(0.)))
    );
}
#[test]
fn bounded_cell_boundary_is_one_ccw_cycle_and_cohort_queries_share_owner() {
    let input = [
        (0, XY::new(0., 0.)),
        (1, XY::new(-2., -2.)),
        (2, XY::new(2., -2.)),
        (3, XY::new(2., 2.)),
        (4, XY::new(-2., 2.)),
        (50, XY::new(0., 0.)),
    ];
    let graph = Delaunay2::from_points(&input, Default::default()).unwrap();
    let view = graph.voronoi();
    let cell = view.cell(50).unwrap();
    assert_eq!(cell.source_ids().collect::<Vec<_>>(), vec![0, 50]);
    assert_eq!(cell.kind(), VoronoiCellKind::Bounded);
    assert_eq!(cell.neighbors().count(), 4);
    let s = view.snapshot(10000).unwrap();
    let i = cell.site_index();
    let start = if i == 0 {
        0
    } else {
        s.cell_ends[i - 1] as usize
    };
    let refs = &s.incidences[start..s.cell_ends[i] as usize];
    let mut area = 0.;
    let mut endpoints = vec![];
    for r in refs {
        let VoronoiEdgeGeometry::Segment { mut vertices } = s.dual_edges[r.edge as usize].geometry
        else {
            panic!("bounded cell has unbounded edge")
        };
        if r.reversed {
            vertices.swap(0, 1);
        }
        let [a, b] = vertices.map(|v| s.vertices[v as usize].point_m);
        area += a.x * b.y - a.y * b.x;
        endpoints.push(vertices);
    }
    assert!(area > 0.);
    for j in 0..endpoints.len() {
        assert_eq!(endpoints[j][1], endpoints[(j + 1) % endpoints.len()][0]);
    }
}
#[test]
fn dual_incidence_orthogonality_and_outward_rays_have_independent_nearest_oracle() {
    for seed in 0..4 {
        let input = data(seed, 32);
        let s = dual(&input);
        assert_eq!(s.vertices.len(), s.primal.triangles.len());
        for (i, e) in s.dual_edges.iter().enumerate() {
            assert_eq!(e.primal_edge, i as u32);
            let refs = s
                .incidences
                .iter()
                .filter(|r| r.edge == i as u32)
                .collect::<Vec<_>>();
            assert_eq!(refs.len(), 2);
            assert_ne!(refs[0].reversed, refs[1].reversed);
            let [a, b] = s.primal.edges[i].map(|v| s.primal.points_m[v as usize]);
            let (origin, d) = match e.geometry {
                VoronoiEdgeGeometry::Segment { vertices } => {
                    let [a, b] = vertices.map(|v| s.vertices[v as usize].point_m);
                    (a, b - a)
                }
                VoronoiEdgeGeometry::Ray {
                    vertex,
                    direction_m,
                } => (s.vertices[vertex as usize].point_m, direction_m),
                VoronoiEdgeGeometry::Line {
                    origin_m,
                    direction_m,
                } => (origin_m, direction_m),
            };
            let base = b - a;
            let dot = d.x * base.x + d.y * base.y;
            assert!(dot.abs() < 1e-9 * (d.x.hypot(d.y) * base.x.hypot(base.y)).max(1.));
            if matches!(e.geometry, VoronoiEdgeGeometry::Ray { .. }) {
                let q = origin + d;
                let dist = |p: XY<f64>| (p.x - q.x).powi(2) + (p.y - q.y).powi(2);
                let nearest = input
                    .iter()
                    .map(|(_, p)| dist(*p))
                    .min_by(f64::total_cmp)
                    .unwrap();
                assert!(
                    (dist(a) - nearest).abs() < 1e-8 * nearest.max(1.),
                    "ray points into a third site's cell"
                );
                assert!((dist(a) - dist(b)).abs() < 1e-8 * nearest.max(1.));
            }
        }
    }
}
#[test]
fn snapshot_record_budget_and_cancellation_do_not_modify_primal() {
    let graph = Delaunay2::from_points(&data(9, 32), Default::default()).unwrap();
    let before = graph.snapshot(10000).unwrap();
    assert!(matches!(
        graph.voronoi().snapshot(1),
        Err(VoronoiError::Graph(DelaunayError::Capacity))
    ));
    let mut last = 0;
    graph
        .voronoi()
        .snapshot_with(100000, |n| {
            assert!(n >= last);
            last = n;
            true
        })
        .unwrap();
    assert!(last > 100);
    // 由真实完成工作取得取消阈值；阈值在完成之后本就不该要求取消。
    for at in [0, last / 4, last / 2, last] {
        let result = graph.voronoi().snapshot_with(100000, |n| n < at);
        assert!(matches!(
            result,
            Err(VoronoiError::Graph(DelaunayError::Cancelled))
        ));
        assert_eq!(graph.snapshot(10000).unwrap(), before);
    }
}
