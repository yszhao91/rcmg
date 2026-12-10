//! 固定profile的实际原子编辑规模探针；构造在计时外，操作内部草稿/映射/重建全部计入。
//! 不是原占位true的速度对照，不以九个样本推断生产延迟或峰值内存。
use rcmg_core::XYZ;
use rcmg_topo::BRep;
use std::{hint::black_box, time::Instant};
fn main() {
    for n in [100, 1000, 10000] {
        let mut model = BRep::new();
        for i in 0..n {
            model.add_vertex(XYZ::new(i as f32, 0., 0.));
        }
        for i in 1..n {
            model.add_edge(i - 1, i);
        }
        let mut times = Vec::new();
        for iteration in 0..10 {
            let mut current = model.clone();
            let start = Instant::now();
            let report = current.kill_edge_vertex(n - 2, n * 4).unwrap();
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(current.vertices.len(), n - 1);
            assert_eq!(current.edges.len(), n - 2);
            assert_eq!(report.map.vertices[n - 1], None);
            black_box(report);
            if iteration != 0 {
                times.push(elapsed);
            }
        }
        let mut sorted = times.clone();
        sorted.sort_by(f64::total_cmp);
        println!(
            "{{\"vertices\":{n},\"debug_assertions\":{},\"samples_ms\":{times:?},\"min_ms\":{},\"median_ms\":{},\"max_ms\":{}}}",
            cfg!(debug_assertions),
            sorted[0],
            sorted[4],
            sorted[8]
        );
    }
}
