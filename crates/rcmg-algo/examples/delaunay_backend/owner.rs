//! 正式Owner与同一Hierarchy后端对照；输入构造/独立oracle在计时外。
use super::*;
use rcmg_algo::delaunay2::{Delaunay2, DelaunayOptions};

pub(super) fn measure(
    source: &[Sample],
    family: &str,
    repeats: usize,
) -> Result<(), Box<dyn Error>> {
    let input: Vec<_> = source
        .iter()
        .map(|s| (s.source as u64, s.point_m))
        .collect();
    let mut by_id = vec![None; source.len()];
    for s in source {
        assert!(by_id[s.source].replace(s).is_none());
    }
    let queries: Vec<_> = (0..128)
        .map(|i| {
            let p = source[(i * 7919) % source.len()].point_m;
            XY::new(p.x + 0.000321, p.y + 0.00037)
        })
        .collect();
    for repeat in 0..repeats {
        let start = Instant::now();
        let mut raw = Dt::<HierarchyHintGenerator<f64>>::new();
        for sample in source.iter().cloned() {
            raw.insert(sample).map_err(|e| format!("{e:?}"))?;
        }
        let raw_ms = start.elapsed().as_secs_f64() * 1000.;
        black_box(&raw);
        drop(raw);
        let start = Instant::now();
        let mut owner = Delaunay2::from_points(&input, DelaunayOptions::default())?;
        let build_ms = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let snapshot = owner.snapshot(10_000_000)?;
        black_box(&snapshot);
        let snapshot_ms = start.elapsed().as_secs_f64() * 1000.;
        assert_eq!(snapshot.source_ids.len(), source.len());
        let start = Instant::now();
        let nearest: Vec<_> = queries
            .iter()
            .map(|q| owner.nearest(*q).unwrap().unwrap().representative())
            .collect();
        let query_ms = start.elapsed().as_secs_f64() * 1000.;
        for (q, &id) in queries.iter().zip(&nearest).take(8) {
            let distance = |p: XY<f64>| (p.x - q.x).powi(2) + (p.y - q.y).powi(2);
            let expected = source
                .iter()
                .map(|s| distance(s.point_m))
                .fold(f64::INFINITY, f64::min);
            assert!(
                (distance(by_id[id as usize].unwrap().point_m) - expected).abs()
                    <= 1e-10 * expected.max(1.)
            );
        }
        let mut edits = Vec::new();
        for i in 0..8 {
            let p = &source[(i * 7919) % source.len()];
            let next = XY::new(p.point_m.x, p.point_m.y + 0.00001);
            for (phase, point) in [("move", next), ("restore", p.point_m)] {
                let start = Instant::now();
                let report = owner.move_point(p.source as u64, point)?;
                let elapsed_ms = start.elapsed().as_secs_f64() * 1000.;
                assert_eq!(owner.site(p.source as u64)?.point_m(), point);
                edits.push(format!("{{\"source\":{},\"phase\":\"{phase}\",\"mode\":\"{:?}\",\"old_degree\":{},\"work\":{},\"ms\":{elapsed_ms}}}",p.source,report.mode,report.old_degree,report.work_units));
            }
        }
        assert_eq!(owner.source_count(), source.len());
        assert_eq!(owner.site_count(), source.len());
        assert_eq!(owner.triangle_count(), snapshot.triangles.len());
        let checksum = owner.original_points().fold(0u64, |a, (id, p)| {
            a ^ id ^ p.x.to_bits().rotate_left(13) ^ p.y.to_bits().rotate_left(29)
        });
        let start = Instant::now();
        drop(owner);
        drop(snapshot);
        let drop_ms = start.elapsed().as_secs_f64() * 1000.;
        println!(
            "{{\"family\":\"{family}\",\"points\":{},\"repeat\":{repeat},\"backend_incremental_ms\":{raw_ms},\"owner_build_ms\":{build_ms},\"owner_overhead_fraction\":{},\"snapshot_ms\":{snapshot_ms},\"query128_ms\":{query_ms},\"drop_ms\":{drop_ms},\"checksum\":{checksum},\"edits\":[{}]}}",
            source.len(),
            build_ms / raw_ms - 1.,
            edits.join(",")
        );
    }
    Ok(())
}
