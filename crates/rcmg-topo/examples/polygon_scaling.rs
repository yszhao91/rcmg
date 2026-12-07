//! 同一实际布尔的规模测量；profile由运行命令选择并另行记录，非商业软件或CAD整体基准。
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::BooleanOp;
use rcmg_topo::polygon::{PolygonOptions, polygon_boolean};
use std::time::Instant;
fn circle(count: usize, x: f64) -> Polygon2<f64> {
    Polygon2::new(
        (0..count)
            .map(|i| {
                let t = i as f64 / count as f64 * core::f64::consts::TAU;
                XY::new(x + 10. * t.cos(), 10. * t.sin())
            })
            .collect(),
    )
}
fn main() {
    for count in [64, 256, 1024, 4096] {
        let a = [circle(count, 0.)];
        let b = [circle(count, 7.)];
        let mut times = Vec::new();
        let mut work = 0;
        let mut area = 0.;
        for round in 0..8 {
            let start = Instant::now();
            let output = polygon_boolean(
                &a,
                &b,
                BooleanOp::Difference,
                PolygonOptions {
                    max_work: 100_000_000,
                    ..Default::default()
                },
            )
            .unwrap();
            let ms = start.elapsed().as_secs_f64() * 1000.;
            work = output.work_units;
            area = output.area_m2().unwrap();
            if round > 0 {
                times.push(ms);
            }
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{{\"vertices_per_operand\":{count},\"median_ms\":{},\"max_ms\":{},\"work_units\":{work},\"area_m2\":{area}}}",
            times[3], times[6]
        );
    }
}
