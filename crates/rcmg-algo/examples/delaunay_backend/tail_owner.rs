//! 各阶段计时相互分开；独立查询检查和作者校验不混入内核耗时。
use super::*;
use rcmg_algo::delaunay2::{Delaunay2, DelaunayOptions};
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::PolygonOptions;
pub(super) struct ResultMetrics {
    pub json: String,
    pub build_ms: f64,
}
pub(super) fn measure(points: &[(u64, XY<f64>)]) -> Result<ResultMetrics, Box<dyn Error>> {
    let stamp = Stamp::start();
    let mut graph = Delaunay2::from_points(points, DelaunayOptions::default())?;
    let build = stamp.finish();
    let stamp = Stamp::start();
    let primal = graph.snapshot(10_000_000)?;
    let snapshot = stamp.finish();
    let stamp = Stamp::start();
    let dual = graph.voronoi().snapshot(10_000_000)?;
    let dual_metric = stamp.finish();
    assert_eq!(dual.dual_edges.len(), primal.edges.len());
    assert_eq!(dual.vertices.len(), primal.triangles.len());
    let mut degrees = vec![0usize; primal.points_m.len()];
    for edge in &primal.edges {
        for &v in edge {
            degrees[v as usize] += 1;
        }
    }
    let high = degrees
        .iter()
        .enumerate()
        .max_by_key(|(_, degree)| **degree)
        .map(|(i, _)| i)
        .ok_or("empty benchmark dataset")?;
    let source = primal.source_ids[if high == 0 {
        0
    } else {
        primal.source_ends[high - 1] as usize
    }];
    let old = graph.site(source)?.point_m();
    let stamp = Stamp::start();
    let moved = graph.move_point(source, XY::new(old.x, old.y + 0.00001))?;
    let move_metric = stamp.finish();
    let stamp = Stamp::start();
    let restored = graph.move_point(source, old)?;
    let restore_metric = stamp.finish();
    let query_points = (0..128)
        .map(|i| {
            let p = points[(i * 7919) % points.len()].1;
            XY::new(p.x + 0.000321, p.y + 0.00037)
        })
        .collect::<Vec<_>>();
    let stamp = Stamp::start();
    let nearest = query_points
        .iter()
        .map(|q| graph.nearest(*q).map(|s| s.map(|s| s.point_m())))
        .collect::<Result<Vec<_>, _>>()?;
    let query = stamp.finish();
    for (q, actual) in query_points.iter().zip(&nearest).take(8) {
        let distance = |p: XY<f64>| (p.x - q.x).powi(2) + (p.y - q.y).powi(2);
        let expected = points
            .iter()
            .map(|p| distance(p.1))
            .fold(f64::INFINITY, f64::min);
        assert!(
            (distance(actual.ok_or("missing nearest")?) - expected).abs()
                <= 1e-10 * expected.max(1.)
        );
    }
    let domain = vec![Polygon2::new(vec![
        XY::new(-1100., -1100.),
        XY::new(1200., -1100.),
        XY::new(1200., 1200.),
        XY::new(-1100., 1200.),
    ])];
    let stamp = Stamp::start();
    let mut area = 0.;
    let mut clip_work = 0usize;
    let mut clip_boundaries = 0usize;
    for i in 0..32.min(points.len()) {
        let cell = graph
            .voronoi()
            .cell(points[(i * 7919) % points.len()].0)?
            .clip_to_domain(
                &domain,
                PolygonOptions {
                    tolerance_m: 1e-7,
                    ..Default::default()
                },
                |_| true,
            )?;
        area += cell.material.area_m2()?;
        clip_work += cell.work_units;
        clip_boundaries += cell.material.boundaries().count();
    }
    let clip = stamp.finish();
    black_box(area);
    // 校验所有原身份及坐标位模式；不使用派生几何猜回原作者。
    let mut originals = points.to_vec();
    originals.sort_unstable_by_key(|p| p.0);
    assert!(
        graph
            .original_points()
            .zip(originals)
            .all(|((id, p), (expected, q))| id == expected
                && p.x.to_bits() == q.x.to_bits()
                && p.y.to_bits() == q.y.to_bits())
    );
    let (triangles, edges, dual_vertices) = (
        primal.triangles.len(),
        primal.edges.len(),
        dual.vertices.len(),
    );
    let stamp = Stamp::start();
    drop(graph);
    drop(primal);
    drop(dual);
    let disposal = stamp.finish();
    Ok(ResultMetrics {
        build_ms: build.ms,
        json: format!(
            "{{\"build\":{},\"snapshot\":{},\"dual_snapshot\":{},\"move\":{},\"restore\":{},\"query128\":{},\"clip_selected32\":{},\"disposal\":{},\"triangles\":{triangles},\"edges\":{edges},\"dual_vertices\":{dual_vertices},\"move_mode\":\"{:?}\",\"restore_mode\":\"{:?}\",\"removed_degree\":{},\"clip_work\":{clip_work},\"clip_boundaries\":{clip_boundaries}}}",
            build.json(),
            snapshot.json(),
            dual_metric.json(),
            move_metric.json(),
            restore_metric.json(),
            query.json(),
            clip.json(),
            disposal.json(),
            moved.mode,
            restored.mode,
            moved.old_degree
        ),
    })
}
