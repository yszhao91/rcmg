//! checked 证书成本与拒绝长尾，独立于不带证书的旧兼容入口。
use rcmg_core::XYZ;
use rcmg_geometry::segment_pair::closest_segment_pair_checked;
use rcmg_scalar::Tolerance;
use std::{hint::black_box, time::Instant};

fn main() {
    let tolerance = Tolerance::new(1e-6, 1e-12, 1e-8, 1e-10).unwrap();
    println!("case,sample,iterations,elapsed_ns,success,rejected,checksum");
    for (case, raw) in [
        (
            "endpoint",
            [[0., 0., 0.], [1., 0., 0.], [0.5, 1., 0.], [2., 2., 0.]],
        ),
        (
            "nearparallel",
            [[0., 0., 0.], [1., 0., 0.], [0., 1e-9, 0.], [1., -1e-9, 0.]],
        ),
        (
            "long-ray",
            [
                [0., 0., 0.],
                [1e6, 0., 0.],
                [5e5, 1., 0.],
                [5e5 + 1e-3, 2., 0.],
            ],
        ),
        (
            "domain-reject",
            [
                [0., 0., 0.],
                [1e200, 0., 0.],
                [0., 1e200, 0.],
                [1e200, 1e200, 0.],
            ],
        ),
    ] {
        let [a, b, c, d] = raw.map(|p| XYZ::new(p[0], p[1], p[2]));
        for sample in 0..32 {
            let iterations = if sample == 0 { 1 } else { 8192 };
            let mut success = 0;
            let mut rejected = 0;
            let mut checksum = 0.;
            let started = Instant::now();
            for _ in 0..iterations {
                match black_box(closest_segment_pair_checked(
                    black_box(a),
                    b,
                    c,
                    d,
                    tolerance,
                )) {
                    Ok(result) => {
                        success += 1;
                        checksum += result.minimum_squared_distance.upper();
                    }
                    Err(_) => rejected += 1,
                }
            }
            println!(
                "{case},{sample},{iterations},{},{success},{rejected},{checksum}",
                started.elapsed().as_nanos()
            );
        }
    }
}
