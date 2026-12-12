//! 原八孔完整事务基准；长度m，记录操作及验证，不包含构建或进程启动耗时。
//! cargo bench -p rcmg-cad --bench eight_hole_sequence -- --iterations 10
#[path = "../tests/support/eight_hole_sequence.rs"]
mod corpus;
use std::{hint::black_box, time::Instant};

fn main() {
    let mut arguments = std::env::args().skip(1);
    let mut iterations = 10usize;
    while let Some(argument) = arguments.next() {
        if argument == "--bench" {
            continue;
        }
        if argument == "--iterations" {
            iterations = arguments
                .next()
                .expect("iterations required")
                .parse()
                .expect("integer iterations");
            assert!(
                (1..=1000).contains(&iterations),
                "iterations must be1..1000"
            );
        } else {
            panic!("unknown argument: {argument}");
        }
    }
    // 先预热；原几何、拓扑、来源、解析质量/重心断言仍逐轮执行，不是删检查的快路径。
    for direction in [-1., 1.] {
        corpus::perforate(direction, 0.001);
    }
    println!(
        "{{\"length_unit\":\"m\",\"dimensions_m\":[0.13,0.11,0.006],\"booleans_per_sample\":8,\"iterations\":{iterations},\"cases\":["
    );
    for (case, direction) in [-1., 1.].into_iter().enumerate() {
        let mut durations = Vec::with_capacity(iterations);
        for _ in 0..iterations {
            let start = Instant::now();
            corpus::perforate(black_box(direction), black_box(0.001));
            durations.push(start.elapsed().as_secs_f64() * 1000.);
        }
        let mut sorted = durations.clone();
        sorted.sort_by(f64::total_cmp);
        let median = sorted[sorted.len() / 2];
        let p95 = sorted[((sorted.len() - 1) as f64 * 0.95).floor() as usize];
        let maximum = sorted[sorted.len() - 1];
        println!(
            "{}{{\"direction\":{direction},\"rounds_ms\":{durations:?},\"median_ms\":{median},\"p95_ms\":{p95},\"maximum_ms\":{maximum}}}",
            if case == 0 { "" } else { "," }
        );
    }
    println!("]}}");
}
