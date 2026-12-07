//! 独立规模探针；只计同一Owner调用，不把进程启动/三角展示时间当内核耗时。
use rcmg_core::XY;
use rcmg_curve::offset::stroke::{OffsetJoin, StrokeOptions};
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::{PolygonOptions, offset_polygons};
use std::time::Instant;
fn main() {
    for count in [64, 256, 1024, 4096] {
        let input = [Polygon2::new(
            (0..count)
                .map(|i| {
                    let t = i as f64 / count as f64 * core::f64::consts::TAU;
                    XY::new(10. * t.cos(), 10. * t.sin())
                })
                .collect(),
        )];
        for distance in [0.5, -0.5] {
            for (name, join) in [
                ("miter", OffsetJoin::Miter { limit: 2. }),
                ("round", OffsetJoin::Round),
            ] {
                let mut times = Vec::new();
                let mut area = 0.;
                let mut work = 0;
                let mut generated = 0;
                for round in 0..8 {
                    let start = Instant::now();
                    let result = offset_polygons(
                        &input,
                        distance,
                        StrokeOptions {
                            join,
                            max_generated_vertices: 100_000,
                            ..Default::default()
                        },
                        PolygonOptions {
                            max_intermediate_records: 500_000,
                            max_work: 100_000_000,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                    let elapsed = start.elapsed().as_secs_f64() * 1000.;
                    area = result.polygons.area_m2().unwrap();
                    work = result.polygons.work_units;
                    generated = result.generated.len();
                    if round > 0 {
                        times.push(elapsed);
                    }
                }
                let a = count as f64 * 0.5 * (2. * core::f64::consts::PI / count as f64).sin();
                let expected = if name == "miter" || distance < 0. {
                    a * (10. + distance / (core::f64::consts::PI / count as f64).cos()).powi(2)
                } else {
                    a * 100.
                        + count as f64 * 20. * (core::f64::consts::PI / count as f64).sin() * 0.5
                        + core::f64::consts::PI * 0.25
                };
                assert!((area - expected).abs() < 0.01, "area {area} != {expected}");
                times.sort_by(f64::total_cmp);
                println!(
                    "{{\"vertices\":{count},\"join\":\"{name}\",\"distance_m\":{distance},\"samples\":7,\"median_ms\":{},\"max_ms\":{},\"area_m2\":{area},\"work_units\":{work},\"generated_pieces\":{generated}}}",
                    times[3], times[6]
                );
            }
        }
    }
}
