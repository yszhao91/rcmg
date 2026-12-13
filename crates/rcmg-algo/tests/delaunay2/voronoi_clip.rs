//! 真实非凸/孔域与独立面积、距离及分区覆盖oracle。
use rcmg_algo::delaunay2::{Delaunay2, voronoi::VoronoiClipError};
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::PolygonOptions;
fn p(x: f64, y: f64) -> XY<f64> {
    XY::new(x, y)
}
fn ring(points: &[[f64; 2]]) -> Polygon2<f64> {
    Polygon2::new(points.iter().map(|q| p(q[0], q[1])).collect())
}
fn square(r: f64) -> Polygon2<f64> {
    ring(&[[-r, -r], [r, -r], [r, r], [-r, r]])
}
fn graph(points: &[[f64; 2]]) -> Delaunay2 {
    Delaunay2::from_points(
        &points
            .iter()
            .enumerate()
            .map(|(i, q)| (i as u64, p(q[0], q[1])))
            .collect::<Vec<_>>(),
        Default::default(),
    )
    .unwrap()
}

#[test]
fn one_site_keeps_real_hole_and_two_sites_split_without_filling_it() {
    let domain = [square(5.), square(1.)];
    let one = graph(&[[0., 0.]]);
    let full = one
        .voronoi()
        .cell(0)
        .unwrap()
        .clip_to_domain(&domain, Default::default(), |_| true)
        .unwrap();
    assert_eq!(full.material.regions.len(), 1);
    assert_eq!(full.material.regions[0].holes.len(), 1);
    assert!((full.material.area_m2().unwrap() - 96.).abs() < 1e-8);
    let two = graph(&[[-3., 0.], [3., 0.]]);
    for id in [0, 1] {
        let cell = two
            .voronoi()
            .cell(id)
            .unwrap()
            .clip_to_domain(&domain, Default::default(), |_| true)
            .unwrap();
        assert!((cell.material.area_m2().unwrap() - 48.).abs() < 1e-8);
        assert_eq!(cell.neighbor_sources, vec![1 - id]);
        assert!(
            cell.material
                .boundaries()
                .flat_map(|b| &b.sources)
                .flatten()
                .all(|s| s.operand <= 1)
        );
    }
}
#[test]
fn concave_domain_can_create_two_disconnected_pieces() {
    let domain = [ring(&[
        [-4., -4.],
        [4., -4.],
        [4., 4.],
        [2., 4.],
        [2., -2.],
        [-2., -2.],
        [-2., 4.],
        [-4., 4.],
    ])];
    let g = graph(&[[0., 4.], [0., -2.]]);
    let result = g
        .voronoi()
        .cell(0)
        .unwrap()
        .clip_to_domain(&domain, Default::default(), |_| true)
        .unwrap();
    assert_eq!(result.material.regions.len(), 2);
    assert!((result.material.area_m2().unwrap() - 12.).abs() < 1e-8);
}
#[test]
fn outside_sites_and_collinear_strips_are_not_ignored() {
    let domain = [square(5.)];
    let g = graph(&[[0., 100.], [0., 0.]]);
    assert!(
        g.voronoi()
            .cell(0)
            .unwrap()
            .clip_to_domain(&domain, Default::default(), |_| true)
            .unwrap()
            .material
            .regions
            .is_empty()
    );
    assert!(
        (g.voronoi()
            .cell(1)
            .unwrap()
            .clip_to_domain(&domain, Default::default(), |_| true)
            .unwrap()
            .material
            .area_m2()
            .unwrap()
            - 100.)
            .abs()
            < 1e-8
    );
    let g = graph(&[[-4., 0.], [0., 0.], [4., 0.]]);
    for (id, area) in [(0, 30.), (1, 40.), (2, 30.)] {
        assert!(
            (g.voronoi()
                .cell(id)
                .unwrap()
                .clip_to_domain(&domain, Default::default(), |_| true)
                .unwrap()
                .material
                .area_m2()
                .unwrap()
                - area)
                .abs()
                < 1e-8
        );
    }
}
#[test]
fn random_cells_cover_domain_and_each_vertex_is_nearest_to_its_source() {
    for seed in 0..4 {
        let points = super::oracle::data(seed, 32);
        let g = Delaunay2::from_points(&points, Default::default()).unwrap();
        let mut total = 0.;
        for &(id, site) in &points {
            let result = g
                .voronoi()
                .cell(id)
                .unwrap()
                .clip_to_domain(&[square(5.)], Default::default(), |_| true)
                .unwrap();
            total += result.material.area_m2().unwrap();
            for q in result
                .material
                .boundaries()
                .flat_map(|b| &b.polygon.vertices)
            {
                let distance = (q.x - site.x).powi(2) + (q.y - site.y).powi(2);
                assert!(points.iter().all(|(_, other)| distance
                    <= (q.x - other.x).powi(2) + (q.y - other.y).powi(2) + 1e-8));
            }
        }
        assert!((total - 100.).abs() < 1e-6, "seed={seed}, area={total}");
    }
}
#[test]
fn cumulative_budget_cancel_and_invalid_material_do_not_mutate_owner() {
    let g = graph(&[[0., 0.], [2., 0.], [0., 2.], [-2., 0.], [0., -2.]]);
    let before = g.snapshot(1000).unwrap();
    let cell = g.voronoi().cell(0).unwrap();
    let mut previous = 0;
    let result = cell
        .clip_to_domain(&[square(5.)], Default::default(), |n| {
            assert!(n >= previous);
            previous = n;
            true
        })
        .unwrap();
    assert_eq!(result.work_units, previous);
    assert!(
        cell.clip_to_domain(&[square(5.)], Default::default(), |n| n < result.work_units
            / 2)
            .is_err()
    );
    assert!(
        cell.clip_to_domain(
            &[square(5.)],
            PolygonOptions {
                max_work: result.work_units - 1,
                ..Default::default()
            },
            |_| true
        )
        .is_err()
    );
    assert!(matches!(
        cell.clip_to_domain(
            &[],
            PolygonOptions {
                tolerance_m: f64::NAN,
                ..Default::default()
            },
            |_| true
        ),
        Err(VoronoiClipError::Material(_))
    ));
    assert_eq!(g.snapshot(1000).unwrap(), before);
}
