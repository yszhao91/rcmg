//! 既有三个公开消费者的固定输入 CPU 测量；可在 Before/After 同样编译。
//! CSV 保存完整样本，冷次/暖批分开；不据此声称 App/GPU/RSS 已达标。
use rcmg_core::XYZ;
use rcmg_geometry::{Point3, Segment3, distance, projection};
use std::{hint::black_box, time::Instant};

type Input = [XYZ<f32>; 4];
type Consumer = fn(Input) -> f32;

fn segment(p: Input) -> f32 {
    let a = Segment3::new(
        Point3::new(p[0].x, p[0].y, p[0].z),
        Point3::new(p[1].x, p[1].y, p[1].z),
    );
    let b = Segment3::new(
        Point3::new(p[2].x, p[2].y, p[2].z),
        Point3::new(p[3].x, p[3].y, p[3].z),
    );
    a.distance_to_segment(&b)
}

fn distance_consumer(p: Input) -> f32 {
    distance::segment_to_segment(p[0], p[1], p[2], p[3])
}

fn projection_consumer(p: Input) -> f32 {
    let a = Segment3::new(
        Point3::new(p[0].x, p[0].y, p[0].z),
        Point3::new(p[1].x, p[1].y, p[1].z),
    );
    let b = Segment3::new(
        Point3::new(p[2].x, p[2].y, p[2].z),
        Point3::new(p[3].x, p[3].y, p[3].z),
    );
    let (first, second) = projection::closest_points_segment_segment(&a, &b);
    (first - second).length()
}

fn main() {
    let cases = [
        (
            "endpoint-recompute",
            [[0., 0., 0.], [1., 0., 0.], [0.5, 1., 0.], [2., 2., 0.]],
        ),
        (
            "parallel",
            [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [1., 1., 0.]],
        ),
        (
            "near-parallel-cross",
            [[0., 0., 0.], [1., 0., 0.], [0., 1e-6, 0.], [1., -1e-6, 0.]],
        ),
        (
            "long-ray-short-edge",
            [
                [0., 0., 0.],
                [1e6, 0., 0.],
                [5e5, 1., 0.],
                [5e5 + 0.125, 2., 0.],
            ],
        ),
        (
            "tiny-edge",
            [
                [0., 0., 0.],
                [1e-8, 0., 0.],
                [0.5e-8, 1e-8, 0.],
                [2e-8, 2e-8, 0.],
            ],
        ),
        (
            "point-point",
            [[0., 0., 0.], [0., 0., 0.], [0., 1., 0.], [0., 1., 0.]],
        ),
    ];
    let consumers: [(&str, Consumer); 3] = [
        ("Segment3", segment),
        ("distance", distance_consumer),
        ("projection", projection_consumer),
    ];
    println!("phase,consumer,case,sample,iterations,elapsed_ns,checksum");
    for (case, raw) in cases {
        let input = raw.map(|p| XYZ::new(p[0], p[1], p[2]));
        for (name, consumer) in consumers {
            let started = Instant::now();
            let first = black_box(consumer(black_box(input)));
            println!(
                "cold,{name},{case},0,1,{},{}",
                started.elapsed().as_nanos(),
                first
            );
            for _ in 0..8 {
                for _ in 0..8192 {
                    black_box(consumer(black_box(input)));
                }
            }
            let mut timings = Vec::with_capacity(31);
            for sample in 0..31 {
                let started = Instant::now();
                let mut checksum = 0.;
                for _ in 0..8192 {
                    checksum += black_box(consumer(black_box(input)));
                }
                let elapsed = started.elapsed().as_nanos();
                black_box(checksum);
                println!("warm,{name},{case},{sample},8192,{elapsed},{checksum}");
                timings.push(elapsed as f64 / 8192.);
            }
            timings.sort_by(f64::total_cmp);
            eprintln!(
                "{name}/{case}: ns-per-call p50={} p95={} p99={} max={}",
                timings[15], timings[29], timings[30], timings[30]
            );
        }
    }
}
